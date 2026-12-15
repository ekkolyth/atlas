# Server routes

A `server` property on a file route. Same file can serve a page *and* an
endpoint.

```ts
export const Route = createFileRoute('/api/health')({
    server: {
        handlers: {
            GET: async ({ request, params }) =>
                Response.json({ ok: true }),
        },
    },
})
```

The path string passed to `createFileRoute` must match the file path exactly.
Each route gets one handler file — `users.ts`, `users.index.ts`, and
`users/index.ts` all resolve to `/users` and erroring on the collision is the
point.

Middleware attaches at two levels. Route-wide:

```ts
server: {
    middleware: [authMiddleware],
    handlers: { GET: …, POST: … },
}
```

Per method, which needs the `createHandlers` form:

```ts
server: {
    handlers: ({ createHandlers }) =>
        createHandlers({
            GET: { middleware: [loggerMiddleware], handler: async () => … },
        }),
}
```

Handlers are plain Web `Request` → `Response`. Set `Content-Type` when
returning JSON by hand, or use `Response.json`. Parse the query string from
`new URL(request.url).searchParams`. Log through the project's logger with one
scope per route topic — never `console.*`, and never the client-side error
reporter, which needs a DOM and a toast host and has neither here. A handler
body past ~100 lines belongs in `src/lib/<topic>.server.ts`, called from the
route.

Never import client-only modules into a handler file.
