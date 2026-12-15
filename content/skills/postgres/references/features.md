# Features and patterns

## Version-tagged features

Check the server version before using any of these.

| Feature | Version | Replaces |
|---|---|---|
| `date_bin('15 minutes', ts, origin)` | `[PG14+]` | `date_trunc` arithmetic for arbitrary intervals |
| JSONB subscripting: `payload['address']['city']` | `[PG14+]` | `->` chains and `jsonb_set` |
| `DETACH PARTITION ... CONCURRENTLY` | `[PG14+]` | A detach holding an exclusive lock |
| `MERGE` | `[PG15+]` | Separate insert, update, and delete statements |
| `UNIQUE ... NULLS NOT DISTINCT` | `[PG15+]` | A partial unique index on the NULL case |
| `MERGE ... RETURNING merge_action()` | `[PG17+]` | — |
| `JSON_TABLE` | `[PG17+]` | `jsonb_to_recordset` and lateral extraction |
| `COPY ... ON_ERROR ignore` | `[PG17+]` | Pre-cleaning input files |
| `transaction_timeout` | `[PG17+]` | — |
| `uuidv7()` | `[PG18+]` | The `pg_uuidv7` extension |
| `RETURNING old.*, new.*` on any DML | `[PG18+]` | A second query for the previous values |
| `PRIMARY KEY (k, during WITHOUT OVERLAPS)` | `[PG18+]` | A hand-written `EXCLUDE USING gist` |
| `CHECK` / `FOREIGN KEY ... NOT ENFORCED` | `[PG18+]` | — |
| Generated columns default to `VIRTUAL` | `[PG18+]` | Always `STORED` |
| `COPY ... REJECT_LIMIT n` | `[PG18+]` | — |
| `casefold(text)` | `[PG18+]` | `lower()` for Unicode case-insensitive matching |
| B-tree skip scan | `[PG18+]` | A separate index on a non-leading column |

## Upsert and MERGE

`INSERT ... ON CONFLICT` for insert-or-update on one table:

```sql
INSERT INTO user_settings (user_id, key, value)
VALUES ($1, $2, $3)
ON CONFLICT (user_id, key)
DO UPDATE SET value = EXCLUDED.value, updated_at = now();

INSERT INTO tags (name) VALUES ('postgres') ON CONFLICT (name) DO NOTHING;

-- conditional update: only restock when low
INSERT INTO inventory (sku, quantity) VALUES ($1, $2)
ON CONFLICT (sku)
DO UPDATE SET quantity = inventory.quantity + EXCLUDED.quantity
WHERE inventory.quantity < 100;
```

- The conflict target needs a unique index or constraint on exactly those
  columns.
- `DO NOTHING ... RETURNING id` returns no row for the conflicting input. Use
  `DO UPDATE` when the caller needs the id back either way.

`MERGE` `[PG15+]` when the source is a table or query, when different matches
need different actions, or when one outcome is a delete:

```sql
MERGE INTO inventory AS target
USING incoming_shipment AS source
ON target.sku = source.sku
WHEN MATCHED AND source.quantity = 0 THEN
    DELETE
WHEN MATCHED THEN
    UPDATE SET quantity = target.quantity + source.quantity
WHEN NOT MATCHED THEN
    INSERT (sku, quantity) VALUES (source.sku, source.quantity);
```

`ON CONFLICT` is safe under concurrent inserts. `MERGE` is not an upsert: two
concurrent `MERGE`s that both find no match can both insert, and one fails on
the unique constraint. Use `ON CONFLICT` when concurrent writers can race on
the same key.

## CTE materialization

Postgres inlines a CTE referenced once and materializes one referenced more
than once. Override with:

- `AS MATERIALIZED` — compute once, to reuse an expensive result or to stop the
  planner pushing filters into it.
- `AS NOT MATERIALIZED` — inline a CTE referenced several times, so outer
  filters reach the base table's indexes.

## JSONB

| Expression | Returns |
|---|---|
| `payload->'address'` | `jsonb` |
| `payload->>'name'` | `text` |
| `payload#>>'{address,city}'` | `text` at a path |
| `payload @> '{"type": "click"}'` | containment — GIN-indexable |
| `payload ? 'error_code'` | key exists — GIN-indexable with `jsonb_ops` only |

- `@>` uses a GIN index. `payload->>'type' = 'click'` does not; it needs an
  expression index on `(payload->>'type')`.
- Modify with `payload || '{"processed": true}'`, `payload - 'key'`, or
  `jsonb_set(payload, '{status,code}', '"200"')`.
- Promote a key to a real column once queries filter, join, or constrain on
  it. JSONB suits attributes that need no foreign key or `CHECK`.

`JSON_TABLE` `[PG17+]` turns a document into rows:

```sql
SELECT jt.*
FROM events,
     JSON_TABLE(payload, '$' COLUMNS (
         event_type text PATH '$.type',
         city text PATH '$.address.city'
     )) AS jt
WHERE jt.event_type = 'click';
```

## Partitioning

Partition a table when it holds tens of millions of rows and more, queries
consistently filter on the partition key, and old data is removed in bulk.
Below that, an index does the job with less machinery.

```sql
CREATE TABLE events (
    id bigint GENERATED ALWAYS AS IDENTITY,
    occurred_at timestamptz NOT NULL,
    payload jsonb,
    PRIMARY KEY (id, occurred_at)
) PARTITION BY RANGE (occurred_at);

CREATE TABLE events_2024_q1 PARTITION OF events
    FOR VALUES FROM ('2024-01-01') TO ('2024-04-01');
```

- Range partitioning by time is the common case. `PARTITION BY LIST` suits a
  small fixed set of tenants or regions.
- Every primary key and unique index includes the partition key.
- A query that does not filter on the partition key reads every partition.
- Exclusion constraints on a partitioned table need `[PG17+]` and must include
  the partition key with equality.
- Create future partitions ahead of time; an insert with no matching partition
  fails.

## Generated columns

`[PG18+]` generated columns are `VIRTUAL` by default — computed on read, never
stored, and not indexable. Declare `STORED` for a column that needs an index,
such as a `tsvector` for full-text search.

```sql
total numeric GENERATED ALWAYS AS (quantity * unit_price) VIRTUAL,
search_text tsvector GENERATED ALWAYS AS (to_tsvector('english', description)) STORED
```

## Bulk loading

| Method | Typical rows/sec | Use |
|---|---|---|
| Single-row `INSERT` | 1,000–5,000 | Normal application writes |
| Multi-row `INSERT ... VALUES` | 10,000–50,000 | Batches from code |
| `COPY FROM` | 100,000–500,000+ | Files and streams |

`COPY FROM '/path'` reads a file on the **database server** and needs server
file privileges. From a client, stream instead: psql's `\copy`, or the driver's
COPY support.

```sql
COPY orders FROM STDIN WITH (FORMAT csv, HEADER true);
COPY (SELECT id, total FROM orders WHERE created_at > $1) TO STDOUT WITH (FORMAT csv, HEADER true);
```

`[PG17+]` `ON_ERROR ignore` skips rows that fail to parse instead of aborting
the load; `[PG18+]` `REJECT_LIMIT n` caps how many it skips.

### Loading through a staging table

Load raw data into a temporary table, then upsert into the real one, so bad
rows never touch it:

```sql
CREATE TEMP TABLE staging_customers (LIKE customers INCLUDING DEFAULTS);
COPY staging_customers FROM STDIN WITH (FORMAT csv, HEADER true);

INSERT INTO customers (id, name, email, updated_at)
SELECT id, name, email, now() FROM staging_customers
ON CONFLICT (id)
DO UPDATE SET name = EXCLUDED.name, email = EXCLUDED.email, updated_at = EXCLUDED.updated_at;
```

Run `ANALYZE` on the target afterwards.

### Replacing a whole table

Load a new copy and swap names in one short transaction:

```sql
CREATE TABLE orders_new (LIKE orders INCLUDING ALL);
COPY orders_new FROM STDIN WITH (FORMAT csv, HEADER true);
ANALYZE orders_new;

BEGIN;
ALTER TABLE orders RENAME TO orders_old;
ALTER TABLE orders_new RENAME TO orders;
DROP TABLE orders_old;
COMMIT;
```

`LIKE ... INCLUDING ALL` does not copy foreign keys, triggers, grants, RLS
policies, or publication membership, and foreign keys from other tables still
point at the old table. Recreate and check each before the swap, or refresh the
data in place when the table's dependencies must survive.

### Updating many rows from code

```sql
UPDATE products p
SET price = v.price
FROM (VALUES (1, 12.99), (2, 15.99)) AS v(id, price)
WHERE p.id = v.id;
```
