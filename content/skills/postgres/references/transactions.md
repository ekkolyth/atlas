# Transactions and isolation

## The three levels

Postgres runs three isolation levels; asking for `READ UNCOMMITTED` gets
`READ COMMITTED`.

| Level | Snapshot | Non-repeatable reads | Phantoms | Serialization anomalies |
|---|---|---|---|---|
| `READ COMMITTED` (default) | New one per statement | Yes | Yes | Yes |
| `REPEATABLE READ` | One per transaction | No | No | Yes (write skew) |
| `SERIALIZABLE` | One per transaction, plus conflict tracking | No | No | No |

```sql
BEGIN ISOLATION LEVEL SERIALIZABLE;
-- ...
COMMIT;

SHOW transaction_isolation;
```

A level can also be set per role or database with
`ALTER ROLE ... SET default_transaction_isolation = 'serializable'`.

## READ COMMITTED

Each statement sees everything committed before it started, including commits
that landed after the transaction began. Two `SELECT`s in one transaction can
return different values.

That is safe for single statements and unsafe for **read, then write based on
the read**. The lost-update fixes are in the skill body: arithmetic in the
`UPDATE`, or `SELECT ... FOR UPDATE` before deciding.

An `UPDATE` that waits on a row another transaction locked re-checks its
`WHERE` against the newly committed version. If the row no longer matches, it
is skipped silently — the statement reports `UPDATE 0`, not an error.

## REPEATABLE READ

The whole transaction reads one snapshot, taken at its first statement. A
report that runs several queries sees consistent data.

Updating a row that a concurrent transaction changed and committed fails with
`could not serialize access due to concurrent update` (`40001`). That is the
point: an error to retry, where `READ COMMITTED` would have overwritten.

It does **not** prevent write skew. Two transactions each read an overlapping
set, each write a different row, and together they break an invariant neither
broke alone:

```
-- invariant: at least one doctor on call; A and B both are
-- T1: SELECT count(*) FROM oncall WHERE on_duty;   -- 2
-- T2: SELECT count(*) FROM oncall WHERE on_duty;   -- 2
-- T1: UPDATE oncall SET on_duty = false WHERE doctor = 'A';
-- T2: UPDATE oncall SET on_duty = false WHERE doctor = 'B';
-- both commit: nobody is on call
```

## SERIALIZABLE

Transactions behave as if they ran one at a time. Postgres tracks read and
write dependencies optimistically rather than taking extra locks, so reads
never block. In the example above, one transaction fails with `40001`.

The cost is per-transaction tracking overhead and more `40001` failures under
contention, so retry logic is required. The guarantee holds only among
transactions that all run at `SERIALIZABLE`; a `READ COMMITTED` transaction in
the mix can still observe non-serializable results.

## Choosing a level

| Situation | Level |
|---|---|
| Ordinary CRUD | `READ COMMITTED`, with arithmetic in the `UPDATE` |
| Counters | `READ COMMITTED` — `SET n = n + 1` is already safe |
| Balance transfers, inventory | `READ COMMITTED` with `SELECT ... FOR UPDATE` |
| A report reading several tables consistently | `REPEATABLE READ` |
| An invariant spanning several rows or tables; check-then-act | `SERIALIZABLE` |

Start at `READ COMMITTED` and move up only for a specific anomaly the
application cannot tolerate.

## Retrying

`40001` (`serialization_failure`) and `40P01` (`deadlock_detected`) are
expected under contention. For each:

1. Roll back and retry the **whole transaction** from `BEGIN` — every read and
   every decision, because the data the transaction decided on has changed.
2. Cap the attempts. Wait between attempts with exponential backoff and
   random jitter, so retriers do not collide again in lockstep.
3. Log each retry and each exhaustion. Frequent retries point at contention or
   a transaction that does too much.
4. Hold external side effects — emails, queue messages, API calls — until after
   `COMMIT`, or a retry repeats them.
5. For deadlocks, also fix the lock order so they stop happening.

The retry loop lives in the application. A PL/pgSQL `EXCEPTION` block rolls
back only its own subtransaction, still inside the same transaction and the
same snapshot, and a serialization failure can surface at `COMMIT`, after the
function returns. A procedure can hold the transaction body; the application
still owns `BEGIN`, `COMMIT`, and the retry.

## Things that hold at every level

- **Long transactions cost.** A long transaction holds its snapshot, so VACUUM
  cannot remove rows it might still see, and at the stricter levels it gives
  conflicts more time to occur.
- **DDL takes strong locks regardless of level.** `ALTER TABLE` and
  `CREATE INDEX` block and are blocked like any other lock.
