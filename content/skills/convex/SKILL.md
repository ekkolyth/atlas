---
name: convex
description: "[atlas] use when writing or reviewing anything under convex/ — queries, mutations, actions, validators, schemas, crons, storage"
ecosystem: db
---


# Convex guidelines

## Function guidelines

### New function syntax

- ALWAYS use the new function syntax for Convex functions. For example:
    ```typescript
    import { query } from "./_generated/server";
    import { v } from "convex/values";
    export const f = query({
        args: {},
        returns: v.null(),
        handler: async (ctx, args) => {
        // Function body
        },
    });
    ```

To define an HTTP endpoint in `convex/http.ts`: [references/http-endpoint-syntax.md](references/http-endpoint-syntax.md).

### Validators

- Below is an example of an array validator:
    ```typescript
    import { mutation } from "./_generated/server";
    import { v } from "convex/values";

    export default mutation({
      args: {
        simpleArray: v.array(v.union(v.string(), v.number())),
      },
      handler: async (ctx, args) => {
        //...
      },
    });
    ```
- Below is an example of a schema with validators that codify a discriminated union type:
    ```typescript
    import { defineSchema, defineTable } from "convex/server";
    import { v } from "convex/values";

    export default defineSchema({
        results: defineTable(
            v.union(
                v.object({
                    kind: v.literal("error"),
                    errorMessage: v.string(),
                }),
                v.object({
                    kind: v.literal("success"),
                    value: v.number(),
                }),
            ),
        )
    });
    ```
- Always use the `v.null()` validator when returning a null value.
- Here are the valid Convex types along with their respective validators:

| Convex Type | TS/JS type  | Example Usage          | Validator                        | Notes |
| ----------- | ----------- | ---------------------- | -------------------------------- | ----- |
| Id          | string      | `doc._id`              | `v.id(tableName)`                | |
| Null        | null        | `null`                 | `v.null()`                       | `undefined` is not valid; use `null` |
| Int64       | bigint      | `3n`                   | `v.int64()`                      | |
| Float64     | number      | `3.1`                  | `v.number()`                     | |
| Boolean     | boolean     | `true`                 | `v.boolean()`                    | |
| String      | string      | `"abc"`                | `v.string()`                     | |
| Bytes       | ArrayBuffer | `new ArrayBuffer(8)`   | `v.bytes()`                      | |
| Array       | Array       | `[1, 3.2, "abc"]`      | `v.array(values)`                | max 8192 values |
| Object      | Object      | `{a: "abc"}`           | `v.object({property: value})`    | max 1024 entries |
| Record      | Record      | `{"a": "1", "b": "2"}` | `v.record(keys, values)`         | |

### Function registration

- Use `internalQuery`, `internalMutation`, and `internalAction` to register internal functions. These are private and can only be called by other Convex functions.
- Use `query`, `mutation`, and `action` to register public functions. Do NOT use these for sensitive internal functions.
- You CANNOT register a function through the `api` or `internal` objects.
- ALWAYS include argument and return validators for all Convex functions. If a function doesn't return anything, include `returns: v.null()`.
- If the JavaScript implementation doesn't have a return value, it implicitly returns `null`.

### Function calling

- Use `ctx.runQuery` to call a query from a query, mutation, or action.
- Use `ctx.runMutation` to call a mutation from a mutation or action.
- Use `ctx.runAction` to call an action from an action.
- ONLY call an action from another action if you need to cross runtimes (e.g. V8 to Node). Otherwise, pull shared code into a helper async function.
- Minimize calls from actions to queries/mutations — splitting logic across multiple calls introduces race condition risk.
- All of these calls take a `FunctionReference`. Do NOT pass the callee function directly.
- When calling a function in the same file via `ctx.runQuery`/etc., add a type annotation on the return value to avoid TypeScript circularity errors.

### Function references

- Use the `api` object (from `convex/_generated/api.ts`) for public functions registered with `query`, `mutation`, or `action`.
- Use the `internal` object for functions registered with `internalQuery`, `internalMutation`, or `internalAction`.
- Convex uses file-based routing: a public function `f` in `convex/example.ts` has the reference `api.example.f`.

### Api design

- Organize files thoughtfully within the `convex/` directory — Convex uses file-based routing.
- Use `query`/`mutation`/`action` for public functions, `internal*` variants for private ones.

To paginate a query: [references/pagination.md](references/pagination.md).

## Error handling

### Throw vs return null

The expected-vs-unexpected split from the logging rule, in Convex form —
absence the caller should handle is a value; a violated requirement is a throw.

- **Throw** when something unexpected happens or a requirement isn't met (missing auth, not found when it must exist, unauthorized access).
- **Return null** when absence is a normal, expected possibility (e.g. "get by id" queries — the record might not exist). Declare it in the validator (`v.union(..., v.null())`) so callers are forced to handle it.

```typescript
// ✅ throw — auth is required
const identity = await ctx.auth.getUserIdentity();
if (!identity) throw new Error("Not authenticated");

// ✅ return null — record may not exist
export const getTask = query({
  args: { taskId: v.id("tasks") },
  returns: v.union(v.object({ ... }), v.null()),
  handler: async (ctx, args) => ctx.db.get(args.taskId),
});
```

### Error messages

Write specific, actionable messages. Never expose internal details to clients.

```typescript
// ✅ good
throw new Error("Email already registered");
throw new Error("Must be 18 or older");
throw new Error("Unauthorized: Admin access required");

// ❌ bad
throw new Error("Error");
throw new Error("Failed");
throw new Error("DB error");
throw new Error("Something went wrong");
```

### Actions

Wrap external API calls in try/catch. Log internally, throw a user-friendly message outward:

```typescript
try {
  const response = await fetch("...");
  if (!response.ok) {
    console.error("External API error:", await response.text());
    throw new Error("Request failed. Please try again.");
  }
} catch (error) {
  console.error("sendEmail failed:", error);
  throw new Error("Unable to send email. Please try again later.");
}
```

## Authentication

Always verify identity at the start of any function that requires it:

```typescript
const identity = await ctx.auth.getUserIdentity();
if (!identity) throw new Error("Not authenticated");
```

After verifying identity, check authorization (ownership/permissions) before any writes:

```typescript
if (task.userId !== user._id) throw new Error("Unauthorized");
```

## Validator guidelines

- `v.bigint()` is deprecated — use `v.int64()` instead.
- Use `v.record()` for record types — `v.map()` and `v.set()` are not supported.

## Schema guidelines

- Always define your schema in `convex/schema.ts`.
- System fields (`_id`, `_creationTime`) are added automatically — don't define them.
- Always include all index fields in the index name: `["field1", "field2"]` → `"by_field1_and_field2"`.
- Index fields must be queried in the same order they are defined.

## TypeScript guidelines

- Use `Id<'tableName'>` (from `_generated/dataModel`) for document ID types — not `string`.
- Use `as const` for string literals in discriminated union types.
- Add `@types/node` to `package.json` when using Node.js built-ins.
- For `Record` types: `v.record(v.id('users'), v.string())` → `Record<Id<'users'>, string>`.

To query a search index: [references/full-text-search.md](references/full-text-search.md).

## Query guidelines

- Do NOT use `.filter()` — define an index and use `.withIndex()` instead.
- Convex queries do NOT support `.delete()` — `.collect()` results and call `ctx.db.delete(row._id)` on each.
- Use `.unique()` to get a single document (throws if multiple match).
- For async iteration use `for await (const row of query)` — don't `.collect()` then iterate.
- Default order is ascending `_creationTime`; use `.order('asc' | 'desc')` explicitly when needed.

## Mutation guidelines

- Use `ctx.db.replace` to fully replace a document (throws if not found).
- Use `ctx.db.patch` to shallow-merge updates (throws if not found).

## Action guidelines

- Add `"use node";` at the top of files using Node.js built-ins.
- Never use `ctx.db` inside actions — actions have no database access.

To define a cron: [references/scheduling-guidelines.md](references/scheduling-guidelines.md).

To read or write file storage: [references/file-storage-guidelines.md](references/file-storage-guidelines.md).
