# Loading and errors

## Loading

Handle `isLoading` inline, in the component that fetches. For a whole page, a
centered spinner; for a section, a line of muted text.

**Don't reach for `loading.tsx` by default.** Where the data layer exposes a
per-query loading flag — especially where reads are subscription-backed and
served from a warm client cache — that flag is faster and more granular than a
route-level Suspense fallback. Use `loading.tsx` only when the route is
async-server-rendered *and* the wait is long enough that a skeleton helps.

## Which errors are failures

Not every caught error is one.

- **Expected** — a request aborted because the user navigated away
  (`AbortError`), a cancelled upload, a background refresh that lost the
  network, a 404 for a thing they asked about, a validation rejection the form
  already renders. Normal flow. Handle it where it happens; don't toast, don't
  report.
- **Unexpected** — everything else. Report it.

`AbortError` earns its name here because an SPA produces one on ordinary
navigation: every in-flight request is cancelled when the route changes. A rule
that toasts every caught error toasts people for clicking a link. It's the
loudest member of a class — cancellation, deliberate teardown, an aborted
background task — where the "failure" is something the app itself chose.

The test for putting an error in front of the user: it followed an action they
just took, **and** there's something they can do about it — retry, fix the
input, or quote an id to support. If neither holds, log it and move on.

## Reporting

Unexpected errors go through the project's error reporter — one helper that
logs, assigns an id, and raises the user-facing toast:

```tsx
import { surfaceError } from '<the project's error reporter>'

try {
    await doThing()
} catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') return
    surfaceError(error, { source: 'use-notes/save' })
}
```

- Call it whatever the project calls it — just **not `reportError`**. That's a
  platform global (`window.reportError`), so a missing import resolves silently
  to something that swallows the call.
- Never `toast.error(...)` directly for an unexpected error. The reporter pairs
  the toast with the log; a bare toast drops the log.
- `source` is `<file-or-hook>/<operation>`, kebab-case, matching the filename.
- Hooks own their error handling. Pages don't try/catch hook calls.

Where the project ships a root `error.tsx` and `global-error.tsx`, don't add a
per-route `error.tsx` unless that route needs its own UI.

## Empty and not-found

Render inline as part of the page. **Don't call `notFound()` for client-side
dependent data** — it trips a hard 404 boundary that can't read client state,
so a record that simply hasn't loaded yet renders as missing.
