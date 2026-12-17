---
description: "TanStack Start — load the tanstack-start skill before writing or reviewing anything under src/routes/."
applyTo: "**/src/routes/**/*.ts,**/src/routes/**/*.tsx"
ecosystem: react
---

# TanStack Start Routes

Anything under `src/routes/` follows the conventions in the **`tanstack-start`
skill** — the isomorphic execution model, file and server routes, typed params
and search, data fetching, head metadata, loading and errors. Invoke it before
writing or reviewing one of these files; material predating the Vite migration
describes a different API.

Routes are folders, Next.js style, in every project: one directory per URL
segment, `(group)/route.tsx` for pathless layouts. Never write dot-separated
flat names or `_`-prefixed layout files.

- ❌ `_api.books.tsx`, `posts.$postId.tsx`, `_authed.tsx`
- ✅ `(api)/books.tsx`, `posts/$postId.tsx`, `(authed)/route.tsx`
