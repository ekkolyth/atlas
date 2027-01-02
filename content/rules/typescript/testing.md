---
description: "TS testing — one runner per repo, colocation, shared helpers, contract-first for wire formats."
applyTo: "**/*.test.ts,**/*.test.tsx,**/*.spec.ts,**/*.spec.tsx,**/__tests__/**/*.ts,**/__tests__/**/*.tsx"
ecosystem: typescript
---

# Testing

One test runner per repo, and every package uses it — the choice is the
project's, and everything below holds under any of them. Don't migrate a suite
between runners as a side effect of another task. Keep tests small, colocated,
and mock-free where possible.

Writing or changing a behavioural test? Load the `testing` skill and run it in
building mode. The test is not done until you have watched it fail with the
behaviour it guards removed or broken.

## Test colocation

Tests live next to the source as `<name>.test.ts` (or `<name>.test.tsx`
for React). Integration suites that span multiple sources go in a
`tests/` folder next to the package.

## Shared helpers

Once a test-scaffold pattern repeats across 2+ files, extract it into a
project-shared test-utils module and consume from there. Redeclared
helpers per file drift silently over time; a shared module keeps one
authoritative shape.

Common concerns worth centralising:

- **Parity helpers** — `AssertEqual<A, B>` (invariant type equality),
  `StripIds<T>` (strip framework brand wrappers), for schema-vs-source
  parity tests. Prefer a single import over repeated `type A extends B`
  inline patterns.
- **Contract loading** — where the project keeps a committed sample for a
  boundary, a `loadContract(dir, filename)` helper that reads the sample
  and returns `unknown` for the schema to parse. Avoid `readFileSync` +
  `path.resolve(__dirname, ...)` blocks scattered per test file.
- **Fetch stubbing** — a `mockFetch()` / `mockFetchSequence()` API that
  replaces `global.fetch`. Reset between tests. Avoid one-off
  `global.fetch = <spy returning a Response>` blocks scattered per file.

The exact package name, import paths, and directory layout for these
helpers live in the project's own local rules.

## Contract samples in tests

`contract-first.md` owns how a wire boundary keeps both sides on one
definition, and the project's framework answers that first. Most TypeScript
boundaries are covered by the framework, a transport the compiler checks, one
schema both sides import, or generated types, and need no sample. A
shared-schema route has a test that calls the handler and parses its real
response body with the schema. With that test in place, a consumer's stub body
for the route is hand-written and parsed by the same schema. The rest of this
section applies only where the project keeps committed samples for that kind
of boundary, or the human picked one.

The test loads the sample file and feeds it through the schema or parser,
and a stubbed transport returns it:

```ts
// ❌ the body is the consumer's assumption, asserted against itself
mockFetch({ status: 200, body: { user: { id: 'u_1', name: 'Ada' } } })

// ✅ the body is what the producer actually sends
mockFetch({ status: 200, body: loadContract('<dir>', 'get-user.json') })
```

Both versions pass. Only the second can fail when the producer changes.
Reserve hand-written bodies for shapes nothing in the repo produces: a
third-party payload with no sample yet, or a deliberate malformed case.

## When NOT to reach for shared helpers

- **Stateful service tests** that need a real DB or HTTP server — those
  are integration tests, separate concern with their own lifecycle.
- **Writing / snapshotting** contracts — helpers like `loadContract`
  only READ; producing a contract is a different flow.

## Mocks

Prefer real dependencies over mocks for anything cheaper than a
network / DB. Type-only mocks (fake generics, inferred stubs) are fine.
Runtime module mocks (the runner's `mock`/`vi.mock`/`jest.mock` equivalent)
should be a last resort; they hide real integration bugs.
