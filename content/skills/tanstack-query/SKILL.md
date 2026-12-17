---
name: tanstack-query
description: "[atlas] use when writing or reviewing useQuery/useMutation, query keys, staleTime, invalidation, or migrating from v4"
ecosystem: react
---

# TanStack Query

Written against **v5** (5.101 at authoring), every claim below checked against
the current docs at <https://tanstack.com/query/latest> and the v5 core source.
There is no React v6 — the v6 line is a Svelte-only adapter over the same v5
core. Confirm anything version-sensitive against the lockfile before relying on
it.

The failure this skill exists for is a v4 pattern that still _compiles_ under
v5 and quietly does something else. Prefer what's here over a remembered
snippet when the two disagree.

## The v5 traps

Ordered by how silently each one fails.

### `isLoading` no longer means "first load"

The one that survives a rename because the old name stayed. v5 renamed the old
`isLoading` to **`isPending`**, then reused `isLoading` for
`isPending && isFetching`. A v4 spinner keyed on `isLoading` compiles, runs, and
now flickers off during a paused or offline fetch where the old flag stayed on.

| Want                                        | Use                                  |
| ------------------------------------------- | ------------------------------------ |
| no data yet                                 | `isPending` (`status === 'pending'`) |
| a request is in flight, background included | `isFetching`                         |
| no data yet **and** actively fetching       | `isLoading`                          |

`status: 'loading'` is likewise now `status: 'pending'`.

### Query callbacks were removed — from queries only

`onSuccess`, `onError`, and `onSettled` are gone from `useQuery`. They are extra
properties on an options object, so passing them is not a type error in every
setup and the code simply never runs. They remain on `useMutation`, which is why
the removal reads as inconsistent and gets missed.

Derive from the data during render, or use `select`. Side effects belong in the
mutation that caused them.

### The positional overload is gone

```ts
useQuery(["user", id], () => fetchUser(id), { enabled: !!id }); // ❌ removed
useQuery({
  queryKey: ["user", id],
  queryFn: () => fetchUser(id),
  enabled: Boolean(id),
}); // ✅
```

### Renames that change behaviour if half-applied

- `cacheTime` → **`gcTime`**. An options object still carrying `cacheTime` is
  ignored, and the query silently takes the 5-minute default.
- `keepPreviousData: true` → **`placeholderData: keepPreviousData`**, importing
  the `keepPreviousData` function.
- `useErrorBoundary` → **`throwOnError`**.
- Infinite queries now **require `initialPageParam`**, and `getNextPageParam`
  returns `undefined` _or_ `null` to mean "no more pages".

## `queryOptions` is the unit of reuse

One factory per key, colocated with its fetcher, feeding every consumer. This
is the single highest-value habit in v5: the key, the fetcher, and the freshness
policy stay together, and `.queryKey` comes back off the object fully typed, so
an invalidation cannot drift from the query it invalidates.

```ts
import { queryOptions } from "@tanstack/react-query";

export const userOptions = (id: string) =>
  queryOptions({
    queryKey: ["user", id],
    queryFn: () => fetchUser(id),
    staleTime: 30_000,
  });

useQuery(userOptions(id));
useSuspenseQuery(userOptions(id));
await queryClient.ensureQueryData(userOptions(id));
queryClient.invalidateQueries({ queryKey: userOptions(id).queryKey });
```

A key assembled inline at two call sites drifts, and the second one silently
reads a different cache entry. Structure keys hierarchically — `['user', id]`,
`['user', id, 'posts']` — because invalidation matches by prefix, and include
every argument the fetcher depends on. Object members inside a key hash
independently of property order.

## The two cache dials

They answer different questions and are routinely conflated.

- **`staleTime`** — how long data is served without a background refetch.
  Default `0`, i.e. stale the moment it arrives, which is why the defaults
  refetch so eagerly. It governs _freshness_.
- **`gcTime`** — how long an **inactive** entry (no mounted observer) survives in
  memory before collection. Default 5 minutes. It governs _memory_, and applies
  only after the last consumer unmounts.

`refetchOnMount`, `refetchOnWindowFocus`, and `refetchOnReconnect` only fire for
data that is already stale, so `staleTime` is the dial that actually quiets
them. Where an external mechanism already pushes invalidation — a websocket-
backed store, a realtime subscription — a long or infinite `staleTime` is
correct and those three defaults are noise. Keep `gcTime` longer than
`staleTime`, or an unmounted query is collected while still nominally fresh and
the remount refetches anyway.

### `initialData` is not `placeholderData`

`initialData` is written into the cache as real data and ages against
`staleTime`, so seeding it from a stale source suppresses the fetch that would
have corrected it. `placeholderData` is never persisted, and `isPlaceholderData`
flags it, which is what you want for showing the previous page while the next
one loads.

## Mutations

- **Optimistic** where the write is likely to succeed and the latency is
  visible. The order is load-bearing: `cancelQueries` first, so an in-flight
  refetch cannot land on top of the optimistic value; snapshot; `setQueryData`;
  return the snapshot as context; roll back in `onError`.
- **Pessimistic** where a wrong intermediate state is worse than the wait —
  money, permissions, destructive actions.
- **Invalidate in `onSettled`**, not `onSuccess`, whenever a failed write can
  also leave the cache stale.

The quietest bug in this library is a missing invalidation after a write: the UI
shows stale data and nothing errors. Reach for the devtools before guessing.

## Errors and retry

Route on the expected-vs-unexpected split. A request aborted because the user
navigated away is not a failure — pass the `signal` through to `fetch` and don't
surface the abort. Errors thrown during render go to an error boundary; errors
from a mutation go through the project's error reporter inside the hook, so call
sites don't try/catch.

Retry defaults to 3 attempts with exponential backoff. Turn it off for
non-idempotent writes and for 4xx responses, which will not become successes by
being asked again.

## Two cheap render mistakes

- **Rest-destructuring the result disables tracked properties.** The hook
  returns a Proxy and re-renders only on fields you actually read;
  `const { data, ...rest } = useQuery(...)` touches everything and reinstates a
  render on every background fetch.
- **`select` must be referentially stable.** An inline arrow re-runs on every
  render. Hoist it or wrap it in `useCallback`.

## Two things this skill does not decide

- **Where the hook lives.** Whether queries are wrapped in a per-domain hook, and
  whether the project ships its own `useQuery` / mutation wrapper carrying toasts
  and error reporting, are the project's calls — read its local rules first.
- **How a dependent query is gated.** Base TanStack Query gates on `enabled`.
  Some adapters replace the option with a sentinel in the args slot instead;
  where an adapter defines its own gate, use the adapter's, because mixing the
  two silently disables one.

Infinite and paginated queries, `useQueries` with `combine`, suspense, SSR and
hydration, prefetching, persistence, and testing setup:

[`references/api.md`](references/api.md)
