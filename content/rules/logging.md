---
description: "Logging — error taxonomy, level semantics, message style, structured attributes, error passing, volume, trace correlation."
applyTo: "**/*.go,**/*.ts,**/*.tsx,**/*.js,**/*.jsx,**/*.mjs,**/*.cjs,**/*.rs,**/*.py,**/*.lua,**/*.swift,**/*.kt,**/*.sh"
---

# Logging

A log line answers "what happened to this operation, and why". How often
something happens is a metric; where the time went is a trace. Use the
project's shared logger. Its API, output format, key convention, and volume
settings live in the project's own logging rule and the logger's code, not
here.

## Expected vs unexpected

Everything below hangs off this split.

- **Expected** — an outcome the code already knows how to describe: invalid
  input, a missing record, denied permission, a cancelled request. Nothing is
  broken. Log at INFO or not at all, show the user what to do next, and wake
  nobody.
- **Unexpected** — a defect or an outage: an impossible null, a dependency
  down, a broken invariant. Log at ERROR and show the user a failure with an
  id they can quote. Alert on the error rate, not on each line.

Return expected outcomes as values (`null`, a result union, a typed sentinel)
and throw or propagate unexpected ones. An expected outcome raised as an
exception gets logged at the wrong level by whoever catches it, because the
catcher no longer knows it was expected.

## Levels

| Level | When |
|---|---|
| DEBUG | Investigation only. Off in production by default; flipped at runtime, not by redeploy. |
| INFO | Normal flow: startup, completed operations, requests, expected errors. |
| WARN | A recoverable anomaly; the operation continues (a retry succeeded late, a fallback was used, a request was slow). |
| ERROR | An unexpected failure: the operation can't continue or data is at risk. |

Every ERROR is something a person would act on. If nobody would, it is a WARN
or it goes.

## Messages and attributes

The message is a short, stable, lowercase string with no period; every
variable part is an attribute. The same operation always emits the same
message, so lines can be grouped and counted.

- Completed: past tense — `connected to db`, `queue drained`.
- Failed: `failed to <verb>` — `failed to connect to db`.
- In progress, for operations slower than ~100ms only: `connecting to db`.

```text
✅ message: "queue drained"               attributes: count=12, duration_ms=340
❌ message: "drained 12 items in 340ms"
```

Attribute keys follow one convention across every service and language in
the project, because a query written against one service has to work against
the next. Where logs reach an OpenTelemetry-native backend, use OTel semantic
convention names (`http.response.status_code`); its built-in queries and
dashboards key off them. Otherwise any stable convention works. The project's
rule records which one.

Every line carries the **service** (the process, set once at boot) and the
component within it (the feature or domain, usually the logger's name). Bind
request-wide attributes like `request_id` and `user_id` once on a child
logger or the request context, not on every call.

## Errors

Pass the whole error on the `error` key, never only its message: the message
loses the type, the cause chain, and the stack. Errors routinely carry a
request config, an `Authorization` header, or a connection string, so redact
in the logger's error serializer once, not at each call site.

Log an error once, where someone decided what to do about it:

- Caught and handled → log at the catch site.
- Caught and rethrown → don't log; the caller will.
- Top-of-stack handler (HTTP middleware, error boundary, `main`) → always
  log, at the level the error's class dictates.

## What to log

- **Operations:** the completion, success or failure. Add a start line only
  for operations slow enough that someone would wonder whether they're
  running.
- **Startup:** each subsystem as it comes up, so a stalled boot shows where
  it stalled. Shutdown logs only cleanup failures.
- **Retries:** one line per operation with `attempts` as an attribute, not
  one per attempt.
- **Outbound calls:** every external call, with the provider, the route
  template, the status, and the duration. Rate limits and cost live there.
- **Inbound requests:** 5xx at ERROR; slow requests at WARN; 4xx and fast
  successes at INFO. A 4xx is the client's mistake, and scanners produce
  them by the thousand, so watch the 4xx rate as a metric rather than
  raising each one.
- **Audit events** (logins, permission changes, denials): marked as audit
  events, so they can be filtered or shipped to a separate sink.

## Volume

Heartbeats, cron ticks, and poll loops are counts, not stories. Record them
as metrics where the project has them, and log the transitions: started
failing, recovered.

High-volume success lines that remain, such as fast successful requests,
are reduced at the logger, never by deleting call sites. Two standard ways:

- **Sample** a fixed fraction and stamp `sample_rate` on each kept line, so
  true volume can be multiplied back out.
- **Rate-limit repeats** within a window, and emit how many were dropped when
  the window closes. Without the count, a loop failing four hundred times
  looks identical to one ticking along quietly.

The project's rule records which one it uses. Errors, warnings, slow
requests, outbound calls, and audit events are never sampled or dropped.

## Correlation

Use W3C Trace Context (`traceparent`), because the gateways, meshes, and APM
agents you didn't write already speak it.

- **Inbound:** read `traceparent`, or start a trace when it's absent, and put
  `trace_id` and `span_id` on every line under that request. Inbound headers
  are client input: validate the format and length, and at a public edge
  accept them only from your own proxy. From anyone else, start a new trace
  and link the incoming one.
- **Outbound:** inject the current `traceparent`, sampling flag included.
- **Off the request path:** a queued job, cron run, or event handler carries
  the enqueuing context, so it joins the trace as a child instead of starting
  a new one.

Without tracing, propagate `X-Request-Id` the same way: accept it from a
trusted proxy after validating it, generate it otherwise, echo it on the
response, and inject it outbound.

## Never log

At any level, DEBUG included:

- Passwords, API keys, OAuth/bearer/refresh tokens, session cookies, and
  decoded JWT payloads (the claims are PII even without the signature).
- `Authorization`, `Cookie`, and `Set-Cookie` header values.
- Request and response bodies, on any route: any of them can carry a
  password change, a card, or a diagnosis.
- Raw URLs with query strings: reset links, signed URLs, and `?api_key=`
  land there. Log the route template (`/users/:id`).
- Connection strings and parameters bound into a query.
- Payment data, health data, government ids, precise location, biometrics.
- Full email, name, phone, or postal address.

Fine to log: request, trace, and span ids; opaque user ids; stack traces from
an already-redacted error; IP addresses, with a retention limit. DEBUG adds
detail, never anything from the list above.

Enforce the list in the logger — redaction paths configured once, and
secret-bearing types that render as `[REDACTED]` — rather than relying on
every call site.

## Tests

Keep INFO on in tests; runners hide output for passing cases, and the lines
help when one fails.
