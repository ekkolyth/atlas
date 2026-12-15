# Selective SSR

Per-route control over what the server does on the initial request, via the
`ssr` property:

- `true` (default) — `beforeLoad` and `loader` run on the server, component
  renders to HTML.
- `'data-only'` — loaders run on the server, component renders on the client.
- `false` — everything waits for hydration.

Reach for `false` or `'data-only'` when a loader or a component genuinely needs
a browser API. `defaultSsr` in `createStart` flips the default app-wide; SPA
mode turns it off entirely. The `ssr` property also takes a function, decided
per request.
