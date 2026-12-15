# Failure signature catalog

Regexes applied against the tail of the failed step's log — last 100 lines.
Match order: **`api_functionality` first**, then `infra_transient`, then
`build_deploy`. If nothing matches, treat as `build_deploy` (default to invoking
/diagnose rather than escalating).

## api_functionality

Escalate immediately. Do NOT invoke `/diagnose`, and do not attempt a fix. Return `escalate: api-change`.

- `TypeScript.*error TS.*(api|schema|route|handler)\.ts`
- `Test.*failed:.*(assertion|expect|toEqual)`
- `convex.*schema (mismatch|conflict)`
- `runtime error.*(handler|action|mutation)`
- `500 Internal Server Error.*/(api|v1)/`
- `panic: runtime error.*<server-source prefix>`

The last pattern is repo-shaped: substitute the path prefixes the repo's own
server code lives under, taken from the manifest's `paths` column.

**Classifier precision caveat.** The `handler.ts` regex will false-positive on any `handler.ts` filename outside real API code (component-level `hooks/handler.ts`, generic package handlers). Escalating a false positive is safer than an incorrect auto-fix — accept the false-positive rate. User overrides case-by-case.

## infra_transient

Invoke `/diagnose`, then apply the plan per [subagent.md](subagent.md) step 6 — inline; that step tabulates what `/repair` contributes. May result in no code change (mere rerun), which takes step 6's no-actionable-plan branch: no commit, straight back to watching. Same-signature guard: if `last_signature == matched_pattern` on the immediate next attempt → return `failed: infra-outage:<pattern>` instead of burning the retry budget on a hosed endpoint.

- `dial tcp .+:22: i/o timeout`
- `connection refused`
- `wait: remote command exited without exit status`
- `TLS handshake timeout`
- `unable to pull image.*(429|502|503)`
- `The runner has received a shutdown signal`
- `Process completed with exit code 124`
- `read: connection reset by peer`
- `ssh: handshake failed`

## build_deploy

Invoke `/diagnose`, then apply the plan per [subagent.md](subagent.md) step 6 — inline; that step tabulates what `/repair` contributes. Fix scope must stay within the deployable's manifest paths plus the shared-library prefixes the manifest declares. Lockfile diffs are expected and not scope-exceeded.

- `Dockerfile:.*RUN.*returned a non-zero code`
- `no space left on device`
- `invalid Compose file`
- `COPY failed:`
- `npm ERR!.*(EACCES|EEXIST|EMFILE)`
- `bun install.*ENOENT`
- `eas build failed:.*(Fingerprint|Prebuild|Bundle)`
- `TypeScript.*error TS\d+.*(tsconfig|next\.config|vite\.config)`
- `actionlint.*error:`
- `Error: Cannot find module '[^']+'`

## Classifier pseudocode

```python
def classify(log_tail: str) -> tuple[str, str]:
    for pattern in API_FUNCTIONALITY:
        if re.search(pattern, log_tail):
            return ("api_functionality", pattern)
    for pattern in INFRA_TRANSIENT:
        if re.search(pattern, log_tail):
            return ("infra_transient", pattern)
    for pattern in BUILD_DEPLOY:
        if re.search(pattern, log_tail):
            return ("build_deploy", pattern)
    return ("build_deploy", "unmatched")  # default — /diagnose figures it out
```
