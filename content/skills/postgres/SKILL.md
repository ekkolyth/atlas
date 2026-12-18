---
name: postgres
description: "[atlas] use when writing or reviewing Postgres SQL — schema, migrations, indexes, query plans, transactions, RLS"
ecosystem: db
---

# Postgres

Written against PostgreSQL 14 through 18. Features newer than 14 carry a
version tag such as `[PG15+]`. Before using one, read the server version the
project actually runs — `SHOW server_version;`, the database image tag, or the
hosting provider's settings — and pick the older form when the tag is above it.

The failure this skill exists for is SQL that works on a small dev database and
then locks a table, loses an update, or scans millions of rows in production.
Each section below is a default with the reason it holds.

A new table or a changed column is a durable data model, so its shape is agreed
under the `contract-first` rule before the migration is written. Parameterizing
queries and allowlisting identifiers is covered by `secure`.

To create a table or add or change a column — keys, column types, foreign keys, constraints: [references/schema-defaults.md](references/schema-defaults.md).

To write a migration that runs against a live table — lock safety per operation, adding NOT NULL, creating indexes, backfills and large deletes: [references/migrations.md](references/migrations.md).

## Query traps

- **`NOT IN (subquery)` returns no rows if the subquery yields a single NULL.**
  Use `NOT EXISTS`.

```sql
SELECT * FROM customers c
WHERE NOT EXISTS (SELECT 1 FROM orders o WHERE o.customer_id = c.id);
```

- **A function or cast on an indexed column disables the index.**
  `WHERE created_at::date = '2024-01-15'` scans every row; write the range:
  `WHERE created_at >= '2024-01-15' AND created_at < '2024-01-16'`. When the
  expression is unavoidable, index the expression itself.
- **`OFFSET` reads and discards every skipped row.** Paginate by key:
  `WHERE id > $1 ORDER BY id LIMIT 20`.
- **`ORDER BY ... LIMIT` on a large table needs an index on the sort columns**,
  or it sorts the whole table to return 20 rows.
- **List columns instead of `SELECT *`.** `*` changes shape when a column is
  added and rules out index-only scans.
- **One query per id is an N+1.** Send the ids as an array:
  `WHERE customer_id = ANY($1::bigint[])`.
- **Never read `xmax = 0` to tell an upsert's insert from its update** — it is
  an implementation detail. `[PG18+]` `RETURNING old.*, new.*` says it
  directly; on older versions use separate statements when the difference
  matters.

## Concurrency

### Lost updates

Under the default `READ COMMITTED`, a read followed by a write based on what
was read can silently overwrite a concurrent change. Two withdrawals both read
1000 and write back their own result; one withdrawal vanishes.

- **Write the arithmetic in the statement:**
  `UPDATE accounts SET balance = balance - 200 WHERE id = 1`. The update
  re-reads the latest committed row, so concurrent updates stack correctly.
- **When the decision needs application logic, lock first:**
  `SELECT ... FOR UPDATE`, decide, then update in the same transaction.
- **An `UPDATE` that waits on a locked row re-checks its `WHERE` against the
  new version and may update 0 rows.** Check the affected-row count when the
  update is a claim, such as `SET status = 'processing' WHERE status = 'pending'`.

### Locks and timeouts

- **Lock rows in a consistent order** — `ORDER BY id FOR UPDATE` — so two
  transactions never wait on each other's rows (deadlock).
- **Queue workers claim jobs with `FOR UPDATE SKIP LOCKED`**, so workers never
  block one another:

```sql
WITH next_batch AS (
    SELECT id FROM job_queue
    WHERE status = 'pending'
    ORDER BY created_at
    LIMIT 10
    FOR UPDATE SKIP LOCKED
)
UPDATE job_queue SET status = 'processing', started_at = now()
WHERE id IN (SELECT id FROM next_batch)
RETURNING *;
```

- **Keep transactions short.** Make HTTP calls and file I/O before `BEGIN` or
  after `COMMIT`. An open transaction holds its locks and stops VACUUM from
  cleaning rows.
- **Bound runaway work:** `statement_timeout`,
  `idle_in_transaction_session_timeout`, and `[PG17+]` `transaction_timeout`.

### Retrying serialization failures

`REPEATABLE READ` and `SERIALIZABLE` report a conflict as an error instead of
losing data. SQLSTATE `40001` (`serialization_failure`) and `40P01`
(`deadlock_detected`) are expected outcomes, and the application must retry:

- Retry the **whole transaction** from `BEGIN`, re-running every read and
  decision — not only the statement that failed.
- Bound the attempts and back off exponentially with jitter. Log retries and
  exhaustion; frequent retries mean contention worth fixing.
- Send emails, messages, and API calls only after `COMMIT`, or a retry sends
  them twice.

Choosing a level, write skew, and why a stored procedure cannot retry its own
transaction: [references/transactions.md](references/transactions.md).

## Connection poolers

Behind a pooler in transaction mode (PgBouncer, and most serverless and hosted
poolers), each transaction can land on a different server connection. Anything
scoped to the session either fails or leaks into another client's queries:

| Session feature | Use instead |
|---|---|
| `SET name = ...` | `SET LOCAL` or `set_config(name, value, true)` inside the transaction |
| `pg_advisory_lock` | `pg_advisory_xact_lock`, released at commit |
| SQL `PREPARE` / `EXECUTE` | The driver's protocol-level prepared statements |
| `LISTEN` / `NOTIFY`, `WITH HOLD` cursors, temp tables across transactions | A direct or session-mode connection |

To add row-level security, write a policy, or define a `SECURITY DEFINER` function, roles, or grants: [references/row-level-security.md](references/row-level-security.md).

## References

- Choosing an index type, column order, partial, covering, expression, and
  partitioned indexes, or finding unused and duplicate ones:
  [references/indexing.md](references/indexing.md).
- A query is slow, a plan needs reading, or you need to see what is running,
  blocked, or most expensive: [references/query-plans.md](references/query-plans.md).
- Choosing an isolation level, or writing retry logic:
  [references/transactions.md](references/transactions.md).
- Writing an upsert or `MERGE`, querying JSONB, partitioning a table, bulk
  loading with `COPY`, or using any version-tagged feature:
  [references/features.md](references/features.md).
