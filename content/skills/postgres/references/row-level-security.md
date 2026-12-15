# Row-level security and roles

RLS filters rows in the database, so a missing `WHERE` in application code
cannot leak another tenant's data.

```sql
ALTER TABLE orders ENABLE ROW LEVEL SECURITY;
ALTER TABLE orders FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON orders
    USING (tenant_id = current_setting('app.tenant_id', true)::bigint)
    WITH CHECK (tenant_id = current_setting('app.tenant_id', true)::bigint);

-- per request, inside the transaction:
SELECT set_config('app.tenant_id', '42', true);
```

- **The table owner bypasses RLS** unless the table has
  `FORCE ROW LEVEL SECURITY`. Superusers and `BYPASSRLS` roles always bypass
  it. The application connects as a role that is neither the owner nor a
  superuser, and tests run as that role, or the policy is never exercised.
- **Set the tenant with `set_config(..., true)`**, which is scoped to the
  transaction. A plain `SET` survives on a pooled connection and hands the next
  client the previous tenant.
- `current_setting(name, true)` returns NULL when the setting is missing, so
  the policy matches no rows instead of erroring.
- **`USING` filters the rows a command can see; `WITH CHECK` validates the rows
  it writes.** An update policy without `WITH CHECK` lets a user move a row to
  another tenant.
- Enabling RLS with no policies denies everything to non-owners.
- Several policies on a table combine with OR. A policy marked `AS RESTRICTIVE`
  is ANDed with them.
- Index the columns policies filter on; every query carries the predicate.

## Functions and privileges

- **Pin `search_path` on every `SECURITY DEFINER` function**, listing
  `pg_temp` last. Otherwise a caller can create an object that shadows the one
  the function meant, and it runs with the definer's privileges.

```sql
CREATE FUNCTION get_balance(account_id bigint) RETURNS numeric
    LANGUAGE sql SECURITY DEFINER
    SET search_path = pg_catalog, pg_temp
AS $$ SELECT balance FROM app.accounts WHERE id = account_id $$;
```

- Grant the application role only what it uses, through group roles.
  `ALTER DEFAULT PRIVILEGES` covers only tables created after it runs; existing
  tables need an explicit `GRANT`. Inserting into an identity column also needs
  `USAGE` on its sequence.
- `REVOKE CREATE ON SCHEMA public FROM PUBLIC;`

Inspecting roles and grants: [query-plans.md](query-plans.md#who-has-access).
