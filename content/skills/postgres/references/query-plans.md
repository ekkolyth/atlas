# Query plans and diagnostics

## Running EXPLAIN

```sql
EXPLAIN (ANALYZE, BUFFERS) SELECT ...;
```

`ANALYZE` executes the query to report real times and row counts. `BUFFERS`
shows cache hits versus disk reads; `[PG18+]` includes it automatically with
`ANALYZE`.

`ANALYZE` really runs the statement, so wrap a write in a transaction and roll
it back:

```sql
BEGIN;
EXPLAIN (ANALYZE, BUFFERS) DELETE FROM orders WHERE ...;
ROLLBACK;
```

Other options:

| Option | Version | Use |
|---|---|---|
| `GENERIC_PLAN` | `[PG16+]` | Plan a query with `$1` parameters without running it |
| `MEMORY` | `[PG17+]` | Planner memory use |
| `SERIALIZE` | `[PG17+]` | Cost of converting the result for the network |

## Reading a plan

Each line reports an estimate and, under `ANALYZE`, the real values:

```
Seq Scan on orders  (cost=0.00..1520.00 rows=50000 width=64)
                    (actual time=0.012..15.432 rows=48573 loops=1)
  Buffers: shared hit=520 read=200
```

- `cost` is in planner units, startup..total. `rows` is the estimate.
- `actual time` is milliseconds **per loop**; multiply by `loops`.
- `shared hit` pages came from cache; `shared read` pages came from disk.

Read from the innermost node outward. To find the bottleneck:

1. Find the node with the highest total `actual time` × `loops`.
2. Compare estimated and actual rows. **A 10x gap means the planner is working
   from bad statistics**, and every choice above that node inherits the error.
3. A high `shared read` means a cold cache or a missing index.
4. A high `Rows Removed by Filter` means the scan reads far more than it keeps.

## Plan nodes

### Scans

| Node | Meaning | A problem when |
|---|---|---|
| `Seq Scan` | Reads the whole table | The table is large and few rows match |
| `Index Scan` | Index lookup, then a table fetch per row | Rarely |
| `Index Only Scan` | Answered from the index alone | Never — the best case |
| `Bitmap Index Scan` → `Bitmap Heap Scan` | Collects matches, then reads table pages in order | Rarely; suits medium selectivity |

A sequential scan is correct for a table of a few thousand rows, or when the
query returns more than about 10–20% of the table.

### Joins

| Node | Suits | Red flag |
|---|---|---|
| `Nested Loop` | Small outer side, indexed inner side | Many outer rows with no index on the inner join column |
| `Hash Join` | Medium to large equality joins | `Batches` above 1: the hash spilled to disk |
| `Merge Join` | Inputs already sorted on the join key | — |

### Other nodes

| Node | Watch for |
|---|---|
| `Sort` | `Sort Method: external merge` means it spilled to disk |
| `HashAggregate` | Spill batches, as with a hash join |
| `Memoize` `[PG14+]` | A low `Hits` to `Misses` ratio |
| `SubPlan` | A correlated subquery run once per outer row |
| `CTE Scan` | A materialized CTE that could have been inlined |

## Common fixes

| Symptom | Fix |
|---|---|
| `Seq Scan` with `Rows Removed by Filter` in the hundreds of thousands | Index the filtered columns |
| `Nested Loop` with `loops` in the tens of thousands over an inner `Seq Scan` | Index the inner join column |
| `Sort Method: external merge` | An index matching the `ORDER BY`, or a higher `work_mem` for this session (`SET LOCAL work_mem = '256MB'`) |
| Estimated 1 row, actual 500,000 | Refresh statistics (below) |
| `SubPlan` with a high `loops` | Rewrite the correlated subquery as a join or a `LATERAL` join |

## Statistics

Autovacuum analyzes tables on its own, but run `ANALYZE orders;` after a bulk
load or a large change.

For a skewed column, sample more:

```sql
ALTER TABLE orders ALTER COLUMN status SET STATISTICS 1000;
ANALYZE orders;
```

For correlated columns, which the planner otherwise treats as independent:

```sql
CREATE STATISTICS addresses_city_state (dependencies, ndistinct, mcv)
    ON city, state FROM addresses;
ANALYZE addresses;
```

What the planner currently believes about a column:

```sql
SELECT attname, n_distinct, most_common_vals, most_common_freqs, correlation
FROM pg_stats
WHERE tablename = 'orders' AND attname = 'status';
```

## Finding the expensive queries

`pg_stat_statements` aggregates every query by shape. It needs
`shared_preload_libraries = 'pg_stat_statements'` on the server, then
`CREATE EXTENSION IF NOT EXISTS pg_stat_statements;`. Most hosted Postgres
providers preload it.

Most total time — the queries worth optimizing first:

```sql
SELECT left(query, 100) AS query,
       calls,
       round(total_exec_time::numeric, 1) AS total_ms,
       round(mean_exec_time::numeric, 1) AS avg_ms,
       round((100.0 * total_exec_time / nullif(sum(total_exec_time) OVER (), 0))::numeric, 1) AS pct_total
FROM pg_stat_statements
WHERE dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
ORDER BY total_exec_time DESC
LIMIT 20;
```

Order by `mean_exec_time` with `WHERE calls >= 10` for the slowest single
executions.

Tables read mostly by sequential scan — likely missing an index:

```sql
SELECT relname AS table_name, seq_scan, seq_tup_read, idx_scan,
       pg_size_pretty(pg_total_relation_size(relid)) AS total_size
FROM pg_stat_user_tables
WHERE seq_scan > 0
ORDER BY seq_tup_read DESC
LIMIT 20;
```

Tables where dead rows outnumber a fifth of the live ones are being vacuumed
too slowly; long transactions are the usual cause:

```sql
SELECT relname AS table_name, n_live_tup, n_dead_tup, last_autovacuum
FROM pg_stat_user_tables
WHERE n_dead_tup > 1000
ORDER BY n_dead_tup DESC
LIMIT 20;
```

## What is running now

```sql
SELECT pid,
       now() - query_start AS duration,
       state,
       wait_event_type,
       wait_event,
       left(query, 100) AS query
FROM pg_stat_activity
WHERE state != 'idle' AND pid != pg_backend_pid()
ORDER BY duration DESC;
```

`state = 'idle in transaction'` with a long duration is an open transaction
holding locks.

To stop one, try `SELECT pg_cancel_backend(<pid>);` first, which cancels the
query. `pg_terminate_backend(<pid>)` closes the whole connection; use it only
when cancelling fails.

## Locks

Which queries are blocked, and by whom:

```sql
SELECT blocked.pid AS blocked_pid,
       blocked.query AS blocked_query,
       blocking.pid AS blocking_pid,
       blocking.query AS blocking_query,
       now() - blocked.query_start AS blocked_for
FROM pg_stat_activity blocked
JOIN LATERAL unnest(pg_blocking_pids(blocked.pid)) AS b(pid) ON true
JOIN pg_stat_activity blocking ON blocking.pid = b.pid;
```

Which statements take which table locks:

| Lock | Taken by | Blocks |
|---|---|---|
| `AccessShareLock` | `SELECT` | `AccessExclusiveLock` only |
| `RowShareLock` | `SELECT FOR UPDATE` / `FOR SHARE` | `ExclusiveLock`, `AccessExclusiveLock` |
| `RowExclusiveLock` | `INSERT`, `UPDATE`, `DELETE` | `ShareLock` and stronger |
| `ShareLock` | `CREATE INDEX` without `CONCURRENTLY` | `RowExclusiveLock` and stronger — all writes |
| `AccessExclusiveLock` | Most `ALTER TABLE`, `DROP TABLE`, `VACUUM FULL` | Everything, including `SELECT` |

A migration waiting for `AccessExclusiveLock` behind one long query also blocks
every query that arrives after it. Setting `lock_timeout` on the migration
session makes it fail fast and retry instead of stalling the table.

## Who has access

```sql
-- role memberships
SELECT r.rolname AS group_role, m.rolname AS member
FROM pg_auth_members am
JOIN pg_roles r ON r.oid = am.roleid
JOIN pg_roles m ON m.oid = am.member
ORDER BY 1, 2;

-- roles that bypass permission checks or RLS
SELECT rolname, rolsuper, rolbypassrls, rolcreaterole, rolcreatedb
FROM pg_roles
WHERE rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb;

-- tables with RLS enabled and forced
SELECT relname, relrowsecurity, relforcerowsecurity
FROM pg_class
WHERE relkind = 'r' AND relnamespace = 'public'::regnamespace;
```

Predefined roles grant common capabilities without per-table grants:
`pg_read_all_data`, `pg_write_all_data`, `pg_monitor` for the statistics views,
`pg_signal_backend` to cancel queries, and `[PG17+]` `pg_maintain` for VACUUM,
ANALYZE, and REINDEX.
