---
name: nextjs
description: "[atlas] use when working under app/ — pages, layouts, routes, Server Components, 'use client', generateMetadata, caching"
ecosystem: react
---

# Next.js App Router

Written against **Next.js 16** (16.3 at authoring), checked against the docs at
<https://nextjs.org/docs/app>. Confirm anything version-sensitive against the
version in the project's lockfile before relying on it.

This skill covers the App Router only. A `pages/` directory is a different
router with different rules, and nothing here transfers to it.

## The v16 traps

Each of these still *compiles* under a pretrained v13–v15 habit, or fails in a
way that reads as unrelated.

### `middleware.ts` is now `proxy.ts`

The filename and the named export both moved, to make the network boundary
explicit. `middleware.ts` still works but is deprecated.

```ts
// proxy.ts
export function proxy(request: Request) {}
```

The `proxy` runtime is **`nodejs` and cannot be configured** — there is no edge
option. A project that genuinely needs the edge runtime stays on
`middleware.ts` for now. Config flags renamed with it:
`skipMiddlewareUrlNormalize` → `skipProxyUrlNormalize`.

### Synchronous `params` is gone, not just deprecated

v15 made `params`, `searchParams`, `cookies()`, `headers()`, and `draftMode()`
promises with a synchronous compatibility shim. v16 removed the shim. Reading
`params.slug` without awaiting is now an error, not a warning.

The reach is wider than pages: `layout`, `route`, `default`, and the image
generators (`opengraph-image`, `twitter-image`, `icon`, `apple-icon`) all take
async `params` too. In the image generators the `id` from
`generateImageMetadata` is *also* a promise now, while `generateImageMetadata`
itself still receives synchronous `params` — an asymmetry worth reading twice.

### Every parallel-route slot needs a `default.js`

Missing ones used to fall back silently; now the **build fails**. Restore the
old behaviour explicitly:

```tsx
// app/@modal/default.tsx
export default function Default() {
    return null
}
```

### `revalidateTag` takes a second argument

`revalidateTag('posts')` is deprecated and raises a TypeScript error. It now
needs a `cacheLife` profile: `revalidateTag('posts', 'max')`. For
read-your-writes semantics — the user changes something and expects to see it
immediately — reach for `updateTag(tag)` in a Server Action instead, which
expires and refreshes within the same request.

### Smaller ones, worth knowing before you debug them

- **Turbopack is the default** for `next dev` and `next build`. A project with
  a custom `webpack` config now *fails* the build rather than ignoring it —
  opt out with `--webpack` or port the config.
- **`next lint` was removed.** `next build` no longer lints. Run the project's
  linter directly.
- **The experimental PPR flag is gone.** `experimental.ppr` and the
  `experimental_ppr` segment config were removed; PPR is now what
  `cacheComponents: true` turns on, and it behaves differently from the v15
  canaries.
- **`serverRuntimeConfig` / `publicRuntimeConfig` were removed.** Use env vars,
  with `NEXT_PUBLIC_` for anything the browser reads.

## Server vs client

Files under `app/` are **Server Components by default**. Don't add
`'use client'` unless the file needs it.

It needs it when the component, or anything it imports, uses hooks
(`useState`, `useEffect`, a custom hook), browser APIs (`window`, `document`,
`localStorage`), event handlers (`onClick`, `onChange`), a client-side query
library, or a third-party UI kit that uses hooks internally. The directive goes
at the very top of the file, above the imports.

**Push the boundary down.** A page stays a server component and imports an
interactive `_components/foo-form.tsx` that carries the directive itself.
Marking a whole `layout.tsx` `'use client'` to make one child interactive drags
the entire subtree into the client bundle.

Server components can render client components. Client components cannot
*import* server components, but they can receive them as `children`.

Never mark a utility or helper file `'use client'` — it's framework-agnostic
code, and the directive only constrains it.

Adding, moving, or naming a route, a route group, or a private folder: [references/route-organization.md](references/route-organization.md).

## Page structure

`page.tsx` is **orchestration only**: read params, call hooks, own dialog and
UI state, compose sub-components, handle post-success routing. It does not
define component functions for sections of itself, and it does not inline table
rows, dialog bodies, list items, or cards.

Sub-components live in `_components/` beside the page, named
`<topic>-<role>.tsx` (`bill-row.tsx`, `commands-table.tsx`), exporting a
PascalCase component of the same name with a `<Component>Props` interface.
Page-only helpers — form schemas, formatters, parsers — go in
`_components/<topic>-helpers.ts`, not in the page file.

Extract when **any** of these holds: a component is defined in the page file at
all; the page passes ~150 lines and contains a 30-line JSX block with an
obvious name; or a piece of JSX would otherwise be duplicated across two render
paths.

Don't extract when the page is a thin proxy or redirect, when the "section" is
a heading and a few lines that read fine top-down, or when splitting would push
6+ props through a component used exactly once. A page under ~100 lines with no
inline components is already fine.

`opengraph-image.tsx` is the exception to colocation — it stays at the route
level, beside `page.tsx` and `_components/`, because the file convention only
wires up at the route boundary.

## Params

In a server component, await them:

```tsx
export default async function Page({
    params,
}: {
    params: Promise<{ budgetId: string }>
}) {
    const { budgetId } = await params
}
```

Better, use the generated helpers. `next typegen` (also run by `next dev` and
`next build`) emits globally available `PageProps`, `LayoutProps`, and
`RouteContext` types keyed by the route literal — no import needed, and the
param keys are checked against the real route:

```tsx
export default async function Page(props: PageProps<'/blog/[slug]'>) {
    const { slug } = await props.params
    const query = await props.searchParams
}
```

A client component can't be `async`, so it reads the same promises through
React's `use()`, or reaches for the navigation hooks:

```tsx
'use client'
import { use } from 'react'
import { useParams, useSearchParams } from 'next/navigation'

const { slug } = use(params) // from props
const params = useParams<{ name: string }>() // typed object, not a promise
const search = useSearchParams().get('search') ?? ''
```

Dynamic segments arrive URL-encoded — `decodeURIComponent` where the value is
displayed or compared, and `encodeURIComponent` again when routing back after a
rename.

Catch-alls: `[...rest]` gives `string[]`, `[[...rest]]` gives
`string[] | undefined`. Reach for one only when the URL shape is genuinely
open-ended (a third-party account UI, a settings tab tree) — never to dodge
defining real routes.

`searchParams` is a plain object, not a `URLSearchParams`. Reading it opts the
page into request-time rendering, so where in the tree you read it decides how
much of the page can still be prerendered.

## Data fetching

**Where it lives** is the load-bearing part:

- **Hook** — queries, mutations, action functions, error handling. The hook is
  the data surface.
- **Page** — calls the hook, owns UI state, composes components.
- **Component** — takes data as props. Components don't fetch.

The one exception is a leaf component owning a self-contained widget, where the
page passes nothing data-related.

Mutations go through the project's mutation wrapper *inside a hook*, never at a
page. The wrapper is where the toast and the error report get attached, so call
sites stay bare.

**Dependent queries** get gated rather than fired with `undefined` args. Base
TanStack Query gates with `enabled`; some client adapters replace that with a
sentinel in the args slot instead. Where an adapter defines its own gate, use
the adapter's — mixing the two silently disables one.

**Server-side reads** use plain `fetch` in an async server component. Route
third-party APIs through your own backend rather than calling them from the
browser; which service owns which upstream is the project's call.

**Caching.** Whether `use cache` applies depends on one config flag, so check
`next.config` before writing either shape:

```tsx
// cacheComponents: false — the previous model
const res = await fetch(url, { next: { revalidate: 3600 } })

// cacheComponents: true — explicit, opt-in
async function getPosts() {
    'use cache'
    cacheLife('hours')
    cacheTag('posts')
    return fetch(url).then((r) => r.json())
}
```

Under Cache Components, caching is entirely opt-in and anything *uncached* —
an async fetch, `cookies()`, `headers()`, `searchParams` — must sit inside a
`<Suspense>` boundary or the route can't produce a static shell. The dev
overlay names the offending route rather than failing quietly. The structural
move it rewards is general: push async work **down** the tree so the shell
above it still prerenders.

Handling a loading state, a caught error, error reporting, or an empty or not-found state: [references/loading-and-errors.md](references/loading-and-errors.md).

## What this skill does not decide

- **Which data client, form library, or component kit.** Those are recorded
  tool decisions, not call-site choices.
- **Filename casing, directory layout outside `app/`, and where shared types
  live.** The project's own conventions — read its local rules.
- **Whether a caught value crossing a network boundary needs parsing.** It
  does; that discipline is repo-wide and lives in its own rule.
