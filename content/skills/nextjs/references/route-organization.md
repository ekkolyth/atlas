# Route organization

Next.js resolves a fixed set of filenames by path. These cannot move:

| File | Role |
|---|---|
| `layout` | wraps all child routes |
| `page` | makes the segment publicly routable |
| `route` | HTTP endpoint (mutually exclusive with `page` in a segment) |
| `loading` | Suspense fallback for the segment |
| `error` / `global-error` | React error boundary |
| `not-found` | not-found UI |
| `template` | layout that remounts per navigation |
| `default` | parallel-route fallback — now mandatory per slot |

`manifest`, `robots`, `sitemap`, `favicon`, and the `icon` / `apple-icon` /
`opengraph-image` / `twitter-image` families are also path-resolved, at the
root of `app/` or the route they belong to. Anything else kept beside them — a
shared constants module, a plugin's entry file — is an ordinary module, not a
framework convention. Check which before treating a path as load-bearing.

Two folder markers do the organizing:

- **`(group)`** — a route group. Organizational only; contributes no URL
  segment. Use it for a shared layout over a subset of routes, or for multiple
  root layouts.
- **`_folder`** — private. Opts the folder *and every subfolder* out of routing
  entirely. This is where colocated components go.

Everything past that is the project's own segmentation, chosen once and held. A
common shape is one group for authenticated UI, one for auth pages, and a
top-level path for public read-only views of otherwise-private resources — so
the path itself signals "anyone with this URL can see this". Segment names are
a URL decision: adopt a scheme for new routes rather than migrating an existing
tree onto one as a side effect of other work.

Under `app/api/`, mirror feature paths — `/api/<service>/<resource>/route.ts`.
