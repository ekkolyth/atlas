---
name: tanstack-start
description: "[atlas] use when working under src/routes/ — createFileRoute, server routes, loaders, validateSearch, createServerFn"
ecosystem: react
---

# TanStack Start

Written against **TanStack Start 1.x** (`@tanstack/react-start` 1.168 /
`@tanstack/react-router` 1.170 at authoring), checked against the docs at
<https://tanstack.com/start/latest>. Confirm anything version-sensitive against
the version in the project's lockfile before relying on it.

Start is a Vite plugin over TanStack Router. Material describing `app.config.ts`,
Vinxi, an `app/` routes directory, or `createAPIFileRoute` predates the Vite
migration and is wrong now — routes live in `src/routes/`, config in
`vite.config.ts`, and server routes are a `server` property on an ordinary file
route.

## Everything is isomorphic by default

This is the single idea the rest of the skill hangs off, and the one most
often assumed backwards.

There is **no `'use client'` directive** and no React Server Components. Every
module under `src/` is compiled into both bundles and runs in both places
unless something explicitly constrains it. All hooks work everywhere. Browser
APIs do not — `window`, `document`, and `localStorage` need a guard or a
`useEffect`.

**Route `loader`s are isomorphic too.** They run on the server for the initial
request and in the browser for every subsequent navigation. This is the trap:

```tsx
// ❌ the secret is compiled into the client bundle
export const Route = createFileRoute('/users')({
    loader: () => fetch(`/api/users?key=${process.env.SECRET}`),
})

// ✅ the read happens inside a server function
const getUsers = createServerFn().handler(() =>
    fetch(`/api/users?key=${process.env.SECRET}`),
)
export const Route = createFileRoute('/users')({
    loader: () => getUsers(),
})
```

Reading `process.env` at **module scope** is wrong twice over: the value can be
inlined into the client bundle, *and* on edge SSR runtimes where env is
injected per request, module-level code evaluates before the env exists, so the
read is `undefined` even on the server. Read env inside a handler, inside
middleware, or behind `createServerOnlyFn`. Client-readable values carry a
`VITE_` prefix.

### Constraining where code runs

| API | Runs | Other environment |
|---|---|---|
| `createServerFn()` | server | callable from the client as an RPC |
| `createServerOnlyFn(fn)` | server | throws |
| `createClientOnlyFn(fn)` | client | throws |
| `createIsomorphicFn().server(…).client(…)` | both, separately | — |
| `<ClientOnly fallback={…}>` | client, after hydration | renders the fallback |
| `useHydrated()` | — | `false` during SSR and first render, `true` after |

A whole file opts in by filename — `*.server.ts` and `*.client.ts` are stripped
from the opposite bundle. When the filename can't change, a side-effect import
does the same job:

```ts
import '@tanstack/react-start/server-only'
```

Both markers in one file is an error; type-only imports are ignored.

Hydration mismatches follow from the same model. Anything that differs between
the two renders — `new Date()`, a random id, a locale lookup — belongs behind
`useEffect`, `useHydrated`, or `<ClientOnly>`.

## Choosing where logic goes

Three tools, and picking the wrong one is the usual cause of an awkward file:

- **Server function** (`createServerFn`) — typed RPC the browser calls, and
  only the browser. Serialization is handled for you. This is the default.
- **Server route** (`server: { handlers }`) — an HTTP endpoint with a URL, for
  callers outside the app: a webhook, a `curl`, a third-party callback, a file
  stream.
- **The data layer's own mutation/action** — when the operation is data-shaped
  and the backend client already owns it.

Server functions chain method, optional middleware, a validator, and a handler:

```ts
import { createServerFn } from '@tanstack/react-start'

const updateUser = createServerFn({ method: 'POST' })
    .validator(userSchema)
    .handler(async ({ data }) => db.users.update(data))
```

`.validator()` accepts a plain function or any Standard Schema. Validate every
server-function input — it's a network boundary, and the validator is also what
types `data` in the handler. Inputs and return values must be serializable
(`FormData` is allowed on `POST`). Throw `redirect({ to: … })` or `notFound()`
rather than returning a sentinel.

Importing a server function into client code is safe by design: the build
replaces the implementation with an RPC stub.

## Route organization

File-based routing over `src/routes/`, generating `routeTree.gen.ts`.

| Convention | Meaning |
|---|---|
| `__root.tsx` | always matched; renders the document shell |
| `route.tsx` | layout for the segment |
| `index.tsx` | leaf at the segment's path |
| `$param.tsx` | dynamic segment |
| `$.tsx` | catch-all — `params._splat` |
| `(group)/` | pathless group; its `route.tsx` is the layout, no URL segment |
| `-anything/` | excluded from the route tree |
| `[.]` | escapes a literal character — `users[.]json.ts` → `/users.json` |

**Routes are folders, Next.js style. This is not a per-project choice.** Every
URL segment is a directory, every pathless layout is a `(group)/` directory
with a `route.tsx`, and a file name holds exactly one segment. Router also
accepts dot-separated flat names (`posts.$postId.tsx`) and `_`-prefixed
pathless layouts (`_layout.tsx`, `_api.books.tsx`). Never write either, in an
existing project or a new one, even when the docs or a generator use them.

```
❌ src/routes/_api.books.tsx
❌ src/routes/posts.$postId.tsx
❌ src/routes/_authed.tsx

✅ src/routes/(api)/books.tsx
✅ src/routes/posts/$postId.tsx
✅ src/routes/(authed)/route.tsx
```

**The dash prefix is what colocation uses.** `routeFileIgnorePrefix` defaults
to `-`, so `-components/` sits inside a route folder without becoming a route.
**Underscore is a routing construct** in Router, not a private marker — a
`_components/` folder becomes a pathless layout and will surprise you.

`__root.tsx` renders the shell and nothing else. Business logic there runs on
every single route:

```tsx
export const Route = createRootRoute({
    head: () => ({
        meta: [{ charSet: 'utf-8' }, { title: 'App' }],
    }),
    component: () => (
        <html>
            <head>
                <HeadContent />
            </head>
            <body>
                <Outlet />
                <Scripts />
            </body>
        </html>
    ),
})
```

Authenticated UI goes under one group whose `route.tsx` carries the guard in
`beforeLoad({ context })`, redirecting when unauthenticated. Public read-only
views of otherwise-private resources get their own top-level path, so the URL
itself says who can see them.

Don't build an `app.tsx`-style wrapper that gates the whole tree — that's what
a group's `route.tsx` is for.

To write an HTTP endpoint with a `server` property, its handlers, or its middleware: [references/server-routes.md](references/server-routes.md).

To read params, search params, or loader data off a route, or to give search params a schema: [references/params-search-and-loader-data.md](references/params-search-and-loader-data.md).

To change what the server renders for a route with the `ssr` property: [references/selective-ssr.md](references/selective-ssr.md).

## Data fetching

**Reads live in a per-domain hook, never inline in a route.** A read is a
query-library call whatever sits behind it — a backend client, an RPC layer,
REST, or a server function. The hook owns the query, the mutation, the error
handling and the invalidation; the route calls the hook and owns UI state; a
component takes data as props and doesn't fetch. The one exception is a leaf
component owning a self-contained widget the parent knows nothing about.

**The route `loader` prefetches; the component reads.** `ensureQueryData` in
the loader, then the same query through the hook in the component — the cache
returns the hydrated data instantly. A direct query call in a route file is
only acceptable in that one-line prefetch position:

```tsx
export const Route = createFileRoute('/')({
    loader: ({ context }) =>
        context.queryClient.ensureQueryData(videosQuery()),
    component: HomePage,
})
```

Use `useSuspenseQuery` where the route prefetches and the data is guaranteed
present; `useQuery` where the component renders its own loading state.

**Mutations live in hooks too**, behind the project's mutation wrapper — that's
where the toast and the error report attach, so call sites stay bare. When one
succeeds, the hook invalidates. Don't scatter `invalidateQueries` calls across
route files.

**Gate dependent queries** rather than firing them with `undefined` args. Base
TanStack Query gates with `enabled`; some client adapters replace that with a
sentinel in the args slot. Where an adapter defines its own gate, use the
adapter's — mixing the two silently disables one.

Route external reads through your own backend rather than calling third-party
APIs from the browser. Inside a server handler, plain `fetch` is right (or the
project's wrapper, where one propagates a request id).

To set a route's title, meta tags, canonical URL, or structured data: [references/head-and-metadata.md](references/head-and-metadata.md).

## Route structure

A route file is **orchestration only**: define the `Route`, read params, search
and loader data off it, call hooks, compose sub-components, handle navigation
after success. It doesn't define component functions for its own sections, and
it doesn't inline table rows, dialog bodies, or cards.

Sub-components go in `-components/` beside the route, named
`<topic>-<role>.tsx` (`model-card.tsx`, `download-dialog.tsx`), exporting a
matching PascalCase component with a `<Component>Props` interface. Per-route
helpers go in `-components/<topic>-helpers.ts`.

Extract when **any** of these holds: a component is defined in the route file
at all; the route passes ~150 lines and holds a 30-line JSX block with an
obvious name; or a piece of JSX would be duplicated across two render paths.

Don't extract when the route is a thin proxy or redirect, when the "section" is
a heading and a few lines that read fine top-down, or when splitting would push
6+ props into a component used once. Routes under ~100 lines with no inline
components are already fine.

To handle a loading state, decide whether a caught error is a failure, report one, or render an error boundary, empty state, or not-found: [references/loading-and-errors.md](references/loading-and-errors.md).

## What this skill does not decide

- **Which data client, form library, or component kit.** Those are recorded
  tool decisions, not call-site choices.
- **Filename casing, directory layout outside `src/routes/`, and where shared
  types live.** The project's own conventions — read its local rules.
- **Whether a value crossing a network boundary needs parsing.** It does; that
  discipline is repo-wide and lives in its own rule.
