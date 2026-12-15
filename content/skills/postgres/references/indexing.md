# Indexing

## Choosing an index type

Pick by the operator the query uses:

| Operator in the `WHERE` | Index |
|---|---|
| `=`, `<`, `>`, `BETWEEN`, `IN`, `IS NULL` on a scalar | B-tree (the default) |
| `@>`, `?`, `?|`, `?&` on `jsonb`; `@>`, `&&` on arrays | GIN |
| `@@` full-text search | GIN on a `tsvector` |
| `ILIKE '%x%'`, similarity | GIN with `pg_trgm` (`gin_trgm_ops`) |
| `&&` on ranges, geometric overlap, nearest neighbour | GiST |
| Range filters on an append-only column whose values follow physical order (an insert timestamp) | BRIN |

Then check the rest:

1. **How many rows match?** Past roughly 10–20% of the table, a sequential
   scan is cheaper and the planner will ignore the index.
2. **Do most queries filter on one subset?** Make it a partial index.
3. **Can the query avoid the table entirely?** Add `INCLUDE` columns for an
   index-only scan.
4. **Does the query filter on an expression?** Index the expression.

Hash indexes support only `=` and are rarely better than B-tree.

### GIN details

- For `jsonb`, `jsonb_path_ops` is 2–3x smaller than the default `jsonb_ops`
  but supports only `@>`. It does not serve `?` key-existence queries.
- GIN is larger and slower to update than B-tree. `[PG18+]` builds GIN indexes
  in parallel.
- For full-text search, store the vector in a generated column and index that:

```sql
ALTER TABLE articles ADD COLUMN search_vector tsvector
    GENERATED ALWAYS AS (to_tsvector('english', title || ' ' || body)) STORED;
CREATE INDEX idx_articles_search ON articles USING gin (search_vector);
```

## Composite column order

Equality columns first, then the range or sort column:

```sql
-- WHERE tenant_id = $1 AND created_at > $2 ORDER BY created_at
CREATE INDEX idx_orders_tenant_created ON orders (tenant_id, created_at);
```

An index on `(a, b, c)` serves filters on `a`, `a, b`, and `a, b, c`. Before
PG18 it does not serve `b` or `c` alone. `[PG18+]` skip scan can use it for `b`
or `c` alone by stepping through each distinct `a`, which works well only when
`a` has few distinct values.

## Partial indexes

Index only the rows queries ask for. The index is smaller and cheaper to
maintain:

```sql
CREATE INDEX idx_orders_active ON orders (customer_id) WHERE status = 'active';
CREATE INDEX idx_orders_shipped ON orders (shipped_at) WHERE shipped_at IS NOT NULL;
```

The planner uses one only when the query's `WHERE` implies the index predicate.

## Covering indexes

`INCLUDE` stores extra columns in the leaf pages without making them part of
the key, so ordering and uniqueness are unchanged and the query never reads the
table:

```sql
-- SELECT email, name FROM users WHERE email = $1
CREATE UNIQUE INDEX idx_users_email ON users (email) INCLUDE (name);
```

## Expression indexes

The query must use the exact expression the index was built on:

```sql
CREATE UNIQUE INDEX idx_users_email_lower ON users (lower(email));
-- WHERE lower(email) = lower($1)

CREATE INDEX idx_events_type ON events ((payload->>'type'));
-- WHERE payload->>'type' = 'click'

-- the expression must be immutable, so pin the time zone of a timestamptz
CREATE INDEX idx_orders_month
    ON orders (date_trunc('month', created_at AT TIME ZONE 'UTC'));
```

## Partitioned tables

- An index created on the parent is created on every existing and future
  partition.
- Every `UNIQUE` or `PRIMARY KEY` index must include all partition key columns.
  On a table partitioned by `occurred_at`, `PRIMARY KEY (id)` fails and
  `PRIMARY KEY (id, occurred_at)` works.
- An index created on one partition stays on that partition.
- `CREATE INDEX CONCURRENTLY` does not work on the parent. Create the parent
  index with `ON ONLY` (it starts invalid), build each partition's index
  concurrently, and attach each one. The parent becomes valid once every
  partition is attached:

```sql
CREATE INDEX idx_events_customer ON ONLY events ((payload->>'customer_id'));

CREATE INDEX CONCURRENTLY idx_events_q1_customer
    ON events_2024_q1 ((payload->>'customer_id'));
ALTER INDEX idx_events_customer ATTACH PARTITION idx_events_q1_customer;
-- repeat for every partition
```

- `REINDEX TABLE CONCURRENTLY events;` reindexes every partition.

## Maintenance

### Rebuilding a bloated index

```sql
REINDEX INDEX CONCURRENTLY idx_orders_customer;
REINDEX TABLE CONCURRENTLY orders;
```

### Size and use

```sql
SELECT indexrelid::regclass AS index_name,
       pg_size_pretty(pg_relation_size(indexrelid)) AS size,
       idx_scan AS scans
FROM pg_stat_user_indexes
ORDER BY pg_relation_size(indexrelid) DESC;
```

### Unused indexes

Every index slows every write. An index with no scans since statistics were
last reset is a candidate to drop — after confirming the statistics cover a
representative period, and that the index does not back a primary key or
unique constraint:

```sql
SELECT relname AS table_name,
       indexrelname AS index_name,
       pg_size_pretty(pg_relation_size(indexrelid)) AS index_size
FROM pg_stat_user_indexes s
JOIN pg_index i USING (indexrelid)
WHERE s.idx_scan = 0 AND NOT i.indisunique
ORDER BY pg_relation_size(indexrelid) DESC;
```

### Duplicate indexes

```sql
SELECT array_agg(indexrelid::regclass) AS indexes,
       indrelid::regclass AS table_name
FROM pg_index
GROUP BY indrelid, indkey
HAVING count(*) > 1;
```

An index on `(a)` is also redundant when `(a, b)` exists. `(a, b)` is not
redundant beside `(a, b, c)` if queries need index-only scans on `(a, b)`.

### Foreign keys without an index

```sql
SELECT c.conrelid::regclass AS table_name,
       c.conname AS constraint_name,
       pg_get_constraintdef(c.oid) AS definition
FROM pg_constraint c
WHERE c.contype = 'f'
  AND NOT EXISTS (
      SELECT 1 FROM pg_index i
      WHERE i.indrelid = c.conrelid
        AND i.indisvalid
        AND i.indpred IS NULL
        AND i.indnkeyatts >= cardinality(c.conkey)
        AND (
            SELECT array_agg(key_attnum ORDER BY ordinality)
            FROM unnest(i.indkey::smallint[]) WITH ORDINALITY AS keys(key_attnum, ordinality)
            WHERE ordinality <= cardinality(c.conkey)
        ) = c.conkey
  );
```
