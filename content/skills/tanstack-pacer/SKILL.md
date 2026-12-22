---
name: tanstack-pacer
description: "[atlas] use when debouncing, throttling, rate limiting, queuing, or batching calls, or a file imports @tanstack/pacer"
ecosystem: typescript
---

# TanStack Pacer

Written against **`@tanstack/pacer` 0.22** and **`@tanstack/react-pacer` 0.23**,
every claim below checked against the current docs at
<https://tanstack.com/pacer>. Pacer is **beta and its API is still changing** —
confirm anything here against the version in the project's lockfile, and expect
a minor bump to move something.

Two failure shapes to watch for. Picking the wrong primitive produces an app
that works and is subtly wrong. Carrying a lodash-shaped habit across produces
code that compiles, runs, and does nothing.

## Pick the primitive first

The choice is not a preference. Each one discards a different subset of the
calls, and the wrong one is invisible in review because the happy path looks
identical.

| Primitive | Behaviour | Fires when calls are continuous | Reach for it when |
|---|---|---|---|
| **Debouncer** | Waits for a gap in activity, then runs once | **Never** | Only the final value matters — search-as-you-type, autosave, resize settle |
| **Throttler** | Runs at most once per `wait`, evenly spaced | Steadily, forever | You need continuous feedback — scroll position, drag, progress, live cursors |
| **RateLimiter** | Runs freely until a quota is spent, then rejects | In a burst, then blocked | A hard ceiling exists — a documented API quota, a paid per-call endpoint |
| **Queuer** | Runs every call, in order, one at a time | Every one, serialised | No call may be dropped — uploads, migrations, ordered writes |
| **Batcher** | Accumulates calls, sends the group | On size or time threshold | Many small calls are cheaper as one — analytics, logs, bulk writes |

The two costly confusions:

- **Debounce where you needed throttle.** A debouncer fires *nothing* while
  activity continues. Under a scroll or a drag — events that never pause — it
  produces one execution when the user stops. The progress bar sits still, then
  jumps to done. Pacer's debouncer deliberately has **no `maxWait`** to paper
  over this; the docs say to reach for throttling instead.
- **Rate-limit where you needed throttle.** A rate limiter is the blunt one: it
  lets everything through until the quota is spent, then rejects the rest of the
  window. That is bursty by construction. It protects a quota; it does not smooth
  a stream. If what you wanted was even spacing, that's the throttler.

Rejections are silent unless you ask for them — pass `onReject` to a
`RateLimiter` (and a `Queuer` with a `maxSize`) or dropped work vanishes with
nothing logged.

## Traps

### Hook state is empty until you pass a selector

The one that costs the most time. Pacer hooks default to subscribing to
**nothing**, so `debouncer.state` is `{}` and every property reads `undefined`.
No warning, no type error at the property access — a pending spinner simply
never appears.

```tsx
const debouncer = useDebouncer(save, { wait: 300 })
debouncer.state.isPending // ❌ undefined — no selector, no subscription

const debouncer = useDebouncer(save, { wait: 300 }, (state) => ({
    isPending: state.isPending,
})) // ✅
```

This is opt-in on purpose: unselected state changes cause no re-render. It also
inverts the default of the sibling table library, whose selector defaults to
subscribing to everything — don't carry an instinct across.

On a bare class instance outside a framework, read `debouncer.store.state`.

### The factory functions return a bare function

`debounce()`, `throttle()`, `rateLimit()`, `queue()`, `asyncQueue()` and friends
return only the bound call — no `.cancel()`, no `.flush()`, no state.

```ts
const search = debounce(fetchResults, { wait: 300 })
search('term')
search.cancel() // ❌ not a function
```

Need to cancel, flush, reconfigure, or inspect? Construct the class:
`new Debouncer(fn, opts)` gives you `maybeExecute`, `cancel`, `flush`,
`setOptions`, and `store.state`.

### `maxWait` does not exist

Pacer's `Debouncer` has no `maxWait`, and the docs state the omission is
deliberate. Passing one is an ignored unknown option, so a debouncer written to
guarantee an execution during sustained activity guarantees nothing. Use a
throttler.

### The tuple-returning hooks

`useDebouncedValue` returns `[value, debouncer]` and `useDebouncedState` returns
`[value, setValue, debouncer]` — same for the throttled, rate-limited, and
queued variants. Assigning the whole tuple to one name yields an array, which is
truthy and renders as garbage rather than throwing.

```tsx
const value = useDebouncedValue(query, { wait: 300 })   // ❌ an array
const [value] = useDebouncedValue(query, { wait: 300 }) // ✅
```

### Queue and batch method names

The classes are **`Queuer`** and **`AsyncQueuer`** (not `Queue`), and everything
adds through **`addItem()`** (not `add()` or `push()`), `Batcher` included. The
processing function goes to the *constructor*, not the call:

```ts
const queuer = new AsyncQueuer(async (item) => upload(item), { concurrency: 2 })
queuer.addItem(file)
```

`concurrency` exists only on `AsyncQueuer` — the sync `Queuer` is serial by
definition and ignores it. Pausing is `stop()` / `start()`, not `pause()`.

## Defaults worth knowing

- **`Debouncer`** — `leading: false`, `trailing: true`. Fires after the gap. Flip
  `leading` on for a button that should act immediately and then ignore repeats.
- **`Throttler`** — `leading: true`, `trailing: true`. Fires immediately, then
  again at the end of the window with the last arguments.
- **`RateLimiter`** — `windowType: 'fixed'`. A fixed window resets wholesale, so
  a burst at the end of one window plus a burst at the start of the next can
  briefly double the intended rate. `'sliding'` expires calls individually and
  holds a steadier rate; prefer it when the quota is enforced by someone else.
- **`Batcher`** — `maxSize: Infinity`, `wait: Infinity`. Set at least one, or
  nothing ever flushes.
- **`Queuer` / `Batcher`** — `started: true`. They begin processing on
  construction unless told otherwise.

## Idiomatic shape

- **One instance per concern, created once.** Constructing a `Debouncer` in a
  render body makes a fresh timer every render and debounces nothing. Use the
  framework hook, or hoist the instance to module scope.
- **Async work wants the async variant.** `AsyncDebouncer`, `AsyncThrottler`,
  `AsyncRateLimiter`, `AsyncQueuer`, `AsyncBatcher` return the settled result and
  give the discarded in-flight call somewhere to go. A sync debouncer wrapping an
  async function debounces the *invocation* and leaves overlapping promises to
  resolve in whatever order they finish — the classic stale-search-result bug.
- **Debounce the effect, not the validator.** Debouncing a cheap synchronous
  check buys nothing and delays the feedback. Wrap what's expensive: the
  request, the write, the recompute.
- **Framework adapters clean up on unmount.** Bare class instances do not — call
  `cancel()` yourself when the owner goes away.

## Two things this skill does not decide

- **Whether a given call needs pacing at all.** Reach for a primitive because
  something is measurably too chatty, not preemptively.
- **Which library owns it.** If the project already paces through its data-fetching
  layer or a UI kit's own debounced input, don't add a second mechanism beside it —
  two layers of timing on one call are near-impossible to reason about.
