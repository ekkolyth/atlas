# Schema defaults

## Keys

- **Identity columns over `serial`.** `bigint GENERATED ALWAYS AS IDENTITY
  PRIMARY KEY`. `serial` creates a loosely owned sequence. Use `INSERT ...
  OVERRIDING SYSTEM VALUE` for the rare explicit id.
- **UUIDv7 over UUIDv4 for UUID keys.** `gen_random_uuid()` is v4: random
  values scatter inserts across the B-tree and fragment it on large tables. v7
  is time-ordered and keeps inserts local. `[PG18+]` has `uuidv7()` built in;
  older versions need the `pg_uuidv7` extension.

```sql
CREATE TABLE events (
    id uuid DEFAULT uuidv7() PRIMARY KEY,  -- [PG18+]
    occurred_at timestamptz NOT NULL DEFAULT now()
);
```

## Column types

- **`timestamptz`, never `timestamp`.** It stores UTC and converts on display;
  `timestamp` throws the time zone away.
- **`text` with a `CHECK` over `varchar(n)`.** `varchar(n)` is no faster, and
  changing `n` is a migration. `email text NOT NULL CHECK (length(email) <= 254)`.
- **`snake_case`, unquoted.** Unquoted identifiers fold to lowercase. A quoted
  `"userId"` needs quotes in every query forever.
- **Small fixed set of values:** `CHECK (status IN (...))` or an enum. An enum
  value can be added but never removed. **A set that grows or needs metadata:**
  a lookup table with a foreign key.

## Foreign keys

- **Index every foreign key column.** Postgres indexes the referenced side, not
  the referencing side. Without the index, joins on the key scan the child
  table, and every delete on the parent scans and locks the child.
- Pick the delete action on purpose:

| Action | Use when |
|---|---|
| `NO ACTION` (default) | Reject a delete that leaves orphans; the check can be deferred if the key is `DEFERRABLE` |
| `RESTRICT` | Reject immediately, never deferred |
| `CASCADE` | The child means nothing without the parent (order items of an order) |
| `SET NULL` | The relationship is optional and the child row survives |

- `DEFERRABLE INITIALLY DEFERRED` lets one transaction insert parent and child
  in either order; the key is checked at commit.

## Constraints

- Put invariants in the database: `CHECK (price > 0)`,
  `CHECK (end_date IS NULL OR end_date > start_date)`.
- **NULLs are distinct in a unique index by default**, so `UNIQUE (email)`
  allows any number of NULL emails. `[PG15+]` `NULLS NOT DISTINCT` allows one.
- **Prevent overlapping ranges in the database**, not with a check-then-insert
  in application code, which races:

```sql
CREATE EXTENSION IF NOT EXISTS btree_gist;

CREATE TABLE room_bookings (
    room_id int NOT NULL,
    during tstzrange NOT NULL,
    EXCLUDE USING gist (room_id WITH =, during WITH &&)
);
-- [PG18+] same guarantee: PRIMARY KEY (room_id, during WITHOUT OVERLAPS)
```
