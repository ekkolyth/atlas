# TanStack Query — wider surface

The areas a query task reaches for occasionally. v5 throughout. The traps that
bite on every task are in `SKILL.md`; this file is the long tail.

## Infinite queries

```ts
const {
    data,
    fetchNextPage,
    hasNextPage,
    isFetchingNextPage,
} = useInfiniteQuery({
    queryKey: ['projects'],
    queryFn: ({ pageParam, signal }) => fetchProjects(pageParam, signal),
    initialPageParam: 0,
    getNextPageParam: (lastPage) => lastPage.nextCursor ?? undefined,
    maxPages: 3,
})
```

- `initialPageParam` is **required** in v5 — omitting it is the most common
  v4→v5 break.
- `getNextPageParam` returns `undefined` or `null` for "no more pages". Anything
  else, including `0` and `''`, is a valid cursor and the list keeps loading.
- `maxPages` caps retained pages; it replaced v4's `refetchPage`, which is gone.
  It works in conjunction with `getNextPageParam` **and** `getPreviousPageParam`,
  so define both — with a cap, pages drop off one end and the list has to be able
  to refill in either direction.
- `data` is `{ pages, pageParams }` — never an array. Flatten at the render
  site or in `select`.

## Paginated (non-infinite) lists

Put the page in the key and hold the previous page's data while the next loads:

```ts
useQuery({
    queryKey: ['todos', page],
    queryFn: () => fetchTodos(page),
    placeholderData: keepPreviousData,
})
```

`isPlaceholderData` is true while showing the old page — use it to disable the
Next control rather than tracking a separate flag.

## Parallel and dynamic queries

Independent hooks already run in parallel. For a list of unknown length, one
hook call cannot vary — use `useQueries`:

```ts
const results = useQueries({
    queries: ids.map((id) => userOptions(id)),
    combine: (results) => ({
        data: results.map((r) => r.data),
        isPending: results.some((r) => r.isPending),
    }),
})
```

`combine` runs on every render, so keep it cheap and referentially stable for
the same reason `select` must be.

## Dependent queries

```ts
const user = useQuery(userOptions(userId))
const posts = useQuery({
    ...postsOptions(userId),
    enabled: Boolean(user.data),
})
```

A gated query sits in `pending` status without fetching. Distinguish it with
`fetchStatus === 'idle'` — `isPending` alone does not tell you whether the query
is waiting on its gate or on the network.

## Suspense

`useSuspenseQuery` and `useSuspenseInfiniteQuery` guarantee `data` is defined and
remove the loading branch entirely. The price is three options that regular
queries have and these do not: **`enabled`** (a suspending query cannot be
conditional), **`placeholderData`**, and **`throwOnError`** (the error always
reaches the boundary).

Two suspense hooks in one component fetch **in serial** — the second doesn't
start until the first resolves. That is a request waterfall, and it is easy to
mistake for a slow endpoint. `useSuspenseQueries` runs them together.

Changing a query key re-suspends and swaps the tree for the fallback, which is
what `placeholderData` would otherwise have covered. Wrap the change in
`startTransition` to keep the old UI on screen instead.

## Prefetching and route loaders

```ts
queryClient.prefetchQuery(userOptions(id))    // fire and forget, never throws
await queryClient.ensureQueryData(userOptions(id)) // resolves with the data
```

`ensureQueryData` returns the cached entry when one exists and fetches
otherwise, which is what a route loader wants. `prefetchQuery` swallows errors
by design — good for a hover prefetch, wrong for a loader whose failure should
surface.

## SSR and hydration

Prefetch into a per-request `QueryClient`, `dehydrate` it, and wrap the tree in
`HydrationBoundary`:

```tsx
const queryClient = makeQueryClient()
await queryClient.prefetchQuery(todosOptions)

return (
    <HydrationBoundary state={dehydrate(queryClient)}>
        <TodoList />
    </HydrationBoundary>
)
```

Never share one `QueryClient` across requests on the server — it leaks one
user's cache into another's response. Create it per request; on the client,
create it once and keep it in a ref or module singleton so a re-render doesn't
discard the cache.

A `staleTime` of `0` on the server means the client immediately refetches
everything that was just streamed to it. Set a non-zero default `staleTime` when
prefetching on the server.

## QueryClient methods worth knowing

```ts
queryClient.getQueryData(key)          // read cache, no fetch
queryClient.setQueryData(key, updater) // write cache directly
queryClient.invalidateQueries({ queryKey })  // mark stale, refetch what's active
queryClient.refetchQueries({ queryKey })     // refetch regardless of staleness
queryClient.removeQueries({ queryKey })      // drop the entry entirely
queryClient.resetQueries({ queryKey })       // back to initialData / pending
queryClient.cancelQueries({ queryKey })      // abort in-flight, for onMutate
```

`invalidateQueries` matches by **prefix** unless given `exact: true`, which is
the whole reason keys are hierarchical. A `predicate` covers what a prefix
cannot.

## Network mode and focus

`networkMode` defaults to `'online'`: with no connection, a query goes to
`fetchStatus: 'paused'` rather than failing. `'offlineFirst'` fetches once and
falls back to cache — the right pick behind a service worker or a local-first
store. `'always'` ignores connectivity entirely.

On React Native there is no window focus event; wire `focusManager` to
`AppState` or focus refetching never happens.

## Testing

```ts
const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
})
```

- Turn **retry off**. Left on, a failing query retries with backoff and the test
  times out instead of asserting the error.
- Build a **fresh client per test**. A shared one carries cache between tests and
  produces order-dependent passes.
- Seed component tests with `setQueryData` rather than mocking the fetcher, when
  what is under test is the rendering rather than the fetching.

## Persistence

`@tanstack/react-query-persist-client` writes the cache to storage and restores
it on boot. Two cautions: anything cached is now at rest wherever the persister
puts it, so filter out queries carrying anything sensitive; and where the server
render returns empty data for a query the persisted client has populated, the
two disagree and hydration mismatches.
