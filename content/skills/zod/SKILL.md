---
name: zod
description: "[atlas] use when writing, reviewing, or testing a zod schema — v4 breaking changes, safeParse, refine, v3 migration"
ecosystem: typescript
---

# Zod

Written against **Zod 4** (4.4.3 at authoring), every claim below checked
against the current docs at <https://zod.dev>. Confirm anything
version-sensitive against the version in the project's lockfile before relying
on it.

The failure this skill exists for is a v3 habit that still *compiles* under v4
and quietly does the wrong thing. Prefer what's here over a remembered pattern
when the two disagree.

## The v4 traps

Ordered by how silently each one fails.

### `reportInput` puts raw input into error issues

Zod deliberately keeps input values *out* of issues by default, precisely to
avoid logging sensitive data. `reportInput` turns that protection off:

```ts
schema.safeParse(body, { reportInput: true }) // issue.input now carries the raw value
```

Issues get logged, shipped to error monitoring, and sometimes returned in an
API response. With the flag on, a submitted password, bearer token, or PII
field rides along into every one of those. **Never enable it on a production
path** — gate it behind a development check if you want it at all.

This is the same discipline the `logging` rule applies to error objects:
redaction is configured once, structurally, because remembering it at each call
site is a discipline problem and discipline loses.

### `z.coerce.boolean()` makes `"false"` true

It wraps the input in `Boolean()`, and every non-empty string is truthy — so
`"false"` and `"0"` both parse as `true`. Silently corrupts env vars, query
params, and form fields.

```ts
z.coerce.boolean().parse('false') // true   ❌
z.stringbool().parse('false')     // false  ✅
```

`z.stringbool()` understands `"true"/"false"`, `"1"/"0"`, `"yes"/"no"`,
`"on"/"off"`, and rejects anything else rather than guessing.

### `required_error` and `invalid_type_error` were dropped

v4 unifies error customisation on a single `error` param taking a string or a
function. The two dropped v3 params are the dangerous ones — passing them is
not an error, so the custom copy simply never appears.

```ts
z.string({ required_error: 'Name is required' })  // ❌ no longer does anything
z.string({ error: 'Name is required' })           // ✅
z.number().min(18, { error: 'Must be 18 or older' })

z.string({
    error: (issue) =>
        issue.input === undefined
            ? 'Name is required'
            : 'Name must be text',
})
```

`message` still works but is deprecated; `errorMap` was renamed to `error`.

### Error formatting moved to top-level functions

`ZodError.format()`, `ZodError.flatten()`, and `z.formatError()` are all
deprecated.

| Want | Use |
|---|---|
| flat `{ formErrors, fieldErrors }` for a form | `z.flattenError(error)` |
| a nested tree mirroring the schema | `z.treeifyError(error)` |
| a human-readable string for a log or CLI | `z.prettifyError(error)` |

### Recursive schemas use a getter

`z.lazy()` still exists in v4 — claims that it was removed are wrong — but the
getter is the v4 idiom, and lazy carries a live footgun:

```ts
const Category = z.object({
    name: z.string(),
    get children() {
        return z.array(Category).optional() // ✅
    },
})

z.lazy(() => Category).optional() // ❌ throws: cannot access before initialization
z.lazy(() => Category.optional()) // ✅ .optional() inside the thunk
```

Never feed a cyclical *value* to a recursive schema — it loops with no error.

## Standing rules

Not version-specific; these hold on any Zod.

- **`safeParse` for anything untrusted.** It returns a discriminated
  `{ success: true, data } | { success: false, error }`, so there's no
  try/catch and no risk of catching an unrelated throw. Keep `parse` for values
  already trusted, where a failure is genuinely a bug.
- **`z.infer<typeof Schema>` is the type.** Never hand-maintain an interface
  beside a schema; the two drift and nothing reports it. `z.input` is the
  pre-transform shape (form state before a `.transform()`); `z.output` is the
  same as `z.infer`.
- **A refinement or transform must never throw.** The docs are explicit —
  "Thrown errors are not caught by Zod" — so the exception escapes `parse`
  instead of becoming an issue. Return a falsy value from `.refine()`, or push
  with `ctx.addIssue()` inside `.superRefine()` when you need several issues or
  a specific `path`.
- **`parseAsync` / `safeParseAsync` once anything in the chain is async.** An
  async refinement or transform under a sync parse throws. Easy to miss when
  only the happy path is tested.
- **`z.object()` strips unknown keys.** Correct when sanitising input, data
  loss when forwarding a payload. `z.strictObject()` rejects them — the right
  default for a contract you own. `z.looseObject()` preserves them, for a proxy
  or passthrough.
- **`z.discriminatedUnion(key, [...])` for tagged unions.** `z.union()` tries
  each branch in turn and reports every branch's failure; the discriminated
  form dispatches on the tag and reports only the branch that actually failed.

## Two things this skill does not decide

- **Where schemas live.** File layout, naming, and whether a schema sits beside
  its boundary or in a shared module are the project's call — read its local
  rules before moving anything.
- **Which validation library.** That's a recorded tool decision, not something
  to re-argue at a call site.

What *is* settled repo-wide is boundary discipline itself — what gets parsed,
and the ban on `as`-casting a parsed result. That's the `typescript/boundary-parsing`
rule, not this skill.
