---
name: secure
description: "[atlas] use when writing or reviewing code at a trust boundary — auth, secrets, user input, uploads, outbound URLs, file paths, LLM output"
---

# Secure

Security checks for code that crosses a **trust boundary**: the point where a value written by someone you don't control enters the system. The steps are the same in both modes:

- **Building** — you are writing code at a trust boundary. Run the steps before the code is done.
- **Reviewing** — you are the security reviewer for a diff, such as `/pr-review`'s security hunter. Run the steps against the diff and report what fails.

## 1. Map the trust boundaries

List every place the change takes in a value it did not write itself. Trust follows who *wrote* a value, not which channel delivered it:

- HTTP requests, form fields, query strings, headers, cookies, uploads, webhooks, WebSocket and `postMessage` data.
- Third-party API responses, queue messages, and **LLM output**.
- Values that look internal because the OS handed them over: another process's command line or environment, filenames on a shared volume, a path inside a job payload.

For each boundary, name what an attacker gains — credentials, another user's data, admin actions, money movement, a shell — and ask the STRIDE questions once:

| Threat | Question |
|---|---|
| Spoofing | Can someone act as another user or service? |
| Tampering | Can data be changed in transit, at rest, or on the way into a query? |
| Repudiation | Can a security-relevant action happen without a log line? |
| Information disclosure | Can data, secrets, or internals leak through a response, log, or error? |
| Denial of service | Can one caller exhaust it — unbounded size, rate, recursion, or fan-out? |
| Elevation of privilege | Can a user reach a resource or action their role does not allow? |

**Done when** every boundary in the change is listed with its asset, or the change is confirmed to cross none. No boundary means no security finding; stop here.

## 2. Check each boundary against the controls

Open only the sections a boundary reaches. Every section that applies is checked in full.

### Access control

- Authorize every request against the specific resource, not only the route: the caller owns it, or their org membership or role permits it. Check the parent too — reading a comment requires access to its post.
- Authorization runs on the server, before the effect.
- Accept only an explicit list of writable fields. Passing a whole request body to an update lets a caller set `role` or `ownerId` (mass assignment).
- A missing resource and a forbidden one return the same response, so IDs cannot be enumerated. Exposed IDs are non-guessable.
- Removing a user from an org, or deleting an account, revokes their sessions, tokens, and API keys immediately.

### Injection

- Parameterize every SQL, NoSQL, and shell call. Values that cannot be parameterized — `ORDER BY` columns, table and column names, sort direction — come from an allowlist. Escape `%` and `_` in `LIKE` patterns.
- Raw-query escape hatches in an ORM get the same scrutiny as hand-written SQL.
- XML parsers disable DTDs, external entities, and XInclude. Office documents and SVG are XML too.
- GraphQL caps query depth, cost, and batched operations, and disables introspection in production.

### Cross-site scripting

- Render through the framework's escaping. Any escape hatch (`dangerouslySetInnerHTML`, `v-html`, `innerHTML`, a markdown renderer allowing HTML) passes through an allowlist sanitizer first.
- Count indirect sources: URL fragments, error messages that echo input, filenames, third-party API data, stored values rendered later in an admin view, SVG uploads, and HTML fed to PDF or email generators.
- Encode for the context the value lands in: HTML, attribute, JavaScript, URL, or CSS.

### CSRF

- Every state-changing request — including login, signup, password reset, and OAuth callbacks — is protected: session cookies set `SameSite=Lax` or `Strict`, and the server checks a token or the `Origin` header.
- A request without a valid token is rejected. Only POST, PUT, PATCH, and DELETE change state.

### Authentication, sessions, and tokens

- Passwords hash with argon2id, bcrypt, or scrypt.
- Session and auth tokens live in cookies that are `HttpOnly`, `Secure`, and `SameSite`, with a bounded lifetime.
- JWT verification pins the expected algorithm and rejects `none`. Tokens carry `exp`, and refresh tokens rotate on use. HMAC secrets are at least 256 random bits from the environment.

### Secrets and data exposure

- Secrets come from the environment. Real `.env*` files and key material are gitignored.
- Secrets stay on the server. Check bundles and source maps, SSR hydration data, hidden fields, data attributes, and public-prefixed env vars (`NEXT_PUBLIC_*`, `VITE_*`, `EXPO_PUBLIC_*`).
- Responses drop internal fields such as password hashes and reset tokens. Error bodies are generic; stack traces and SQL errors go to server logs only.
- Logs and URLs carry identifiers only — no passwords, tokens, or full card numbers.
- A secret that reached a remote is compromised: rotate it first, then purge history.

### Redirects and server-side fetches

- A redirect target is a relative path starting with a single `/`, or a host on an allowlist, or a key looked up in a fixed map.
- A server fetch of a user-influenced URL allows only `http` and `https`, resolves **all** DNS records, rejects private, loopback, link-local, and cloud metadata addresses (`169.254.169.254`, `metadata.google.internal`) for IPv4 and IPv6, and either refuses redirects or re-checks every hop. It sets a timeout and a response size cap. For high-risk fetches, pin the resolved IP so DNS rebinding cannot swap it.

Parser tricks an allowlist has to survive: [references/bypasses.md](references/bypasses.md).

### Uploads

- Allowlist extensions and verify magic bytes, because the caller sets the extension and `Content-Type`. Cap size on the server.
- Store under a random name outside the web root, or on a separate domain. Serve with `X-Content-Type-Options: nosniff` and, where the file is not meant to render, `Content-Disposition: attachment`.
- Sanitize or refuse SVG. Validate every path extracted from an archive (zip slip).

Attack table and magic bytes: [references/bypasses.md](references/bypasses.md).

### File paths and destructive operations

- Prefer an indirect reference — a key mapped to a fixed path — over a user-supplied path.
- Otherwise resolve the path with symlinks followed and confirm it sits under the base directory.
- Before a delete, move, or overwrite on a derived path, require all three: the resolved target is under an allowlisted root, it is at least one level below that root, and ownership evidence was read before the operation. On refusal, log the target and stop; never fall back to a broader path.

### Headers, CORS, and rate limits

- Responses set `Strict-Transport-Security`, a `Content-Security-Policy` starting from `default-src 'self'`, `X-Content-Type-Options: nosniff`, `frame-ancestors 'none'` or `X-Frame-Options: DENY`, and `Referrer-Policy`.
- CORS allows an explicit origin list from configuration.
- Auth endpoints are rate limited strictly. With more than one instance serving traffic, the limiter uses a shared store; an in-memory counter becomes the limit times the instance count.

### Dependencies

- A new dependency is reviewed with its lockfile diff and install scripts: maintainer, release age, typosquat risk (`crossenv` vs `cross-env`), transitive graph. Approve install scripts one by one.
- The package manager's native audit runs against the committed lockfile. Triage critical and high findings by whether the vulnerable code is reachable, and apply each upgrade on its own with its changelog read and tests run.

### LLM features

- Model output is untrusted input: parse it, validate it against a schema, and encode it before it reaches `eval`, SQL, a shell, the DOM, or a file path.
- Untrusted text in the context can carry instructions, so permissions are enforced in code.
- Secrets, other tenants' data, and the full system prompt stay out of the context window. Tool arguments are validated, destructive tool calls are confirmed, and tokens, request rate, and recursion depth are capped.

### Personal data

- Each new personal-data field has a stated purpose, a retention limit, and a working deletion path that covers caches, search indexes, and analytics copies.
- Sending personal data to an analytics, ad, or LLM vendor is sharing, and needs consent.

**Done when** every boundary from step 1 has had every applicable section checked, each check either passing or recorded as a failure with `path/to/file:42`.

## 3. Report or fix

A failure is a finding only when you can name the input that reaches it and what goes wrong. A control that is missing but unreachable is a comment, not a finding.

- **Building** — fix each failure before the code is done. These changes need the user's approval before you make them, because they change what the system trusts: a new or changed auth flow, a new category of stored sensitive data, a new external integration, a CORS change, a new upload handler, a rate-limit change, or a new role or permission grant.
- **Reviewing** — report each failure in the caller's finding format, with the file and line, the attacking input, and the effect. A change from the approval list above that the diff makes without recorded approval is itself a finding.

**Done when** every failure is fixed or reported, and any approval-list change is surfaced to the user.
