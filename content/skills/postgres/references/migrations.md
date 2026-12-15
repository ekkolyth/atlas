# Migrations

Every `ALTER TABLE` takes a lock. What decides whether a migration is safe on a
live table is how long it holds that lock, and that depends on whether it
rewrites or scans the table.

| Operation | Safe on a live table? |
|---|---|
| `ADD COLUMN`, nullable, no default | Yes — catalog change only |
| `ADD COLUMN ... DEFAULT x`, non-volatile `x` | Yes — default stored in the catalog |
| `ADD COLUMN ... DEFAULT x`, volatile `x` (`random()`, `gen_random_uuid()`, `clock_timestamp()`) | No — rewrites every row |
| `DROP COLUMN` | Yes — marks the column dropped |
| `ALTER COLUMN TYPE` | No — rewrites the table under an exclusive lock |
| `ALTER COLUMN SET NOT NULL` | No — scans the table; use the pattern below |
| `ADD CONSTRAINT ... NOT VALID` | Yes — skips existing rows |
| `VALIDATE CONSTRAINT` | Yes — scans, but reads and writes continue |
| `CREATE INDEX` | No — blocks writes for the whole build; use `CONCURRENTLY` |

## Adding NOT NULL to an existing column

```sql
ALTER TABLE orders ADD CONSTRAINT orders_status_nn
    CHECK (status IS NOT NULL) NOT VALID;            -- instant
ALTER TABLE orders VALIDATE CONSTRAINT orders_status_nn;  -- scans, non-blocking
ALTER TABLE orders ALTER COLUMN status SET NOT NULL;  -- instant: the valid CHECK proves it
ALTER TABLE orders DROP CONSTRAINT orders_status_nn;
```

The same `NOT VALID` then `VALIDATE` split works for foreign keys and other
`CHECK` constraints.

## Creating indexes

`CREATE INDEX CONCURRENTLY` keeps writes flowing, with three catches:

- It cannot run inside a transaction block, so a migration tool that wraps
  each file in a transaction needs that disabled for this file.
- A failed build leaves an `INVALID` index behind. Find them with
  `SELECT indexrelid::regclass FROM pg_index WHERE NOT indisvalid;`, drop, and
  retry.
- A partitioned parent does not support it. See
  [indexing.md](indexing.md).

## Backfills and large deletes

Update or delete in batches of a few thousand rows, **one batch per
transaction, committing between batches**. A loop inside a `DO` block or a
function is still one transaction: locks, WAL, and dead rows pile up until it
ends.

```sql
-- run repeatedly from the client until it reports 0 rows
UPDATE orders SET status = 'archived'
WHERE id IN (
    SELECT id FROM orders
    WHERE status = 'completed' AND created_at < now() - interval '2 years'
    LIMIT 5000
    FOR UPDATE SKIP LOCKED
);
```

On a table partitioned by time, removing old data is
`DETACH PARTITION ... CONCURRENTLY` `[PG14+]` then `DROP TABLE`, not `DELETE`.
