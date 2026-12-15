---
name: watch
description: "[atlas] use when the user says /watch or asks to watch/monitor deploys — loop GH Actions, Vercel, EAS, Convex until green"
---

# /watch

## Overview

Post-push deploy monitor. Enumerates every deployable affected by the pushed SHA, dispatches one subagent per deployable, orchestrates dependency waves, polls with adaptive cadence, invokes `/diagnose` and applies the plan it returns on infra/build/deploy failures, escalates on api-change, loops until green.

`/watch` is one of four skills authorized to run `git push` — `/pr`, `/pr-feedback`, and `/pr-merge` are the others — per the carve-outs in `.claude/rules/git-workflow.md`. Every subagent it dispatches inherits this authorization for the duration of its rebuild loop.

## When to use

- Right after `git push` on any branch, when the user wants CI + deploys watched to green.
- User types `/watch` (with or without a SHA argument).
- User says "watch deploys", "watch the push", "monitor deploys", "monitor the push".
- User asks to keep an eye on GH Actions / Vercel / EAS / Convex / the self-hosted stacks after a push.

Do NOT invoke `/watch`:
- On PR-only workflows (no push has happened).
- To rerun a workflow the user manually cancelled.
- To fix a bug the user has not seen fail in CI.

## Vocabulary

`/watch` operates on **deployables** — target artifacts each with a row in the repo-local manifest, whose shape [manifest.md](manifest.md) defines. When a deployable's watch fails and the subagent invokes `/diagnose`, that failure is the **thread** `/diagnose` reasons about, and the fix-shaped plan it returns is what the subagent then applies, running `/repair` inline rather than invoking it — [subagent.md](subagent.md) step 6 tabulates which of its steps survive that transplant. `/watch` orchestrates deployables; a diagnosis and its fix operate on one thread. Do not conflate.

## Workflow

1. **Resolve the SHA.** No arg → `git rev-parse HEAD`. `<sha>` arg → treat as sha. `--resume` → read `.agents/state/watch-<sha>.json` and continue from last recorded state. Confirm branch via `git rev-parse --abbrev-ref HEAD`.

2. **Enumerate affected deployables.** Run `git diff --name-only <sha>~1..<sha>`. Match each touched path against the repo-local deployable manifest (shape defined in [manifest.md](manifest.md)). Shared-path rule: a touch under any shared-library prefix the manifest declares affects every deployable.

   Then drop two categories before scheduling:
   - **Parked** deployables (`parked: yes`) — their workflow jobs are gated behind `if: false`, so no run is ever created. Waiting produces a false `gh-queue-stuck` 30 minutes later.
   - **Duplicates on a shared workflow** — collapse every deployable riding one run into a single watched surface. One run, one subagent.

3. **Build the wave schedule.** Topological sort by dep edges in [manifest.md](manifest.md). Print the plan, naming anything skipped and why:

   ```
   sha <sha> — <n> deployables affected (<m> parked, skipped: <names>)
   wave 0: <a>, <b>
   wave 1: <c> (depends on: <a>), <d> (depends on: <b>)
   ```

4. **Write scratch state.** Path `.agents/state/watch-<sha>.json`. Fields: `sha`, `branch`, `started_at`, `affected_deployables`, `waves`, `deployables` (per-deployable status + attempts + gh_run_id + last_signature + commits_landed). `.agents/state/` is gitignored.

5. **For each wave in order:**
   a. Gather cross-app context — for each deployable in this wave, probe every declared dep and record concrete facts per [manifest.md](manifest.md)'s `cross_app_context field defs`. Facts must be concrete (URLs, statuses, SHAs), never "check X".
   b. Fan-out cap 8 subagents per wave. Larger waves chunk alphabetically in 8-wide sub-waves.
   c. Dispatch one `Agent(subagent_type: general-purpose)` per watched surface in a single message (parallel) — one per deployable, except that a shared workflow gets a single subagent covering every deployable on it. Each subagent prompt uses the template in [subagent.md](subagent.md) with all fields filled, including `deploy_host` so the health check hits the right machine.
   d. `ScheduleWakeup` with adaptive cadence:
      - 270s if any in-flight run is `in_progress`
      - 60s in the ~2-min window after a run flips `completed`
      - 1200s if only EAS long-poll remains
   e. On every wake: read each subagent's return JSON, update scratch state, decide next action per Return format in [subagent.md](subagent.md).
   f. Barrier: advance to next wave only when every subagent in this wave returned `ready`. Any `failed`/`escalate` → mark downstream `blocked` and jump to Termination.

6. **Termination.**
   - All `ready` → print green summary, delete scratch state, done.
   - Any `escalate: api-change` → print red summary, STOP, DO NOT push. This escalation fires at classification, before `/diagnose` is ever invoked, so there is no diagnosis transcript to point at — point the user at the failing run URL, the matched signature, and the redacted log tail the subagent classified.
   - Any `escalate: scope-exceeded` → same as api-change.
   - Any `failed: infra-outage:<sig>` → print red summary, ask user to investigate infra, do not retry.
   - Any `failed: expo-verify-exhausted` → same as infra-outage; do not spend more build credits.
   - Any `failed: gh-job-stuck` / `gh-queue-stuck` / `eas-timeout` → print red summary, ask user; do not retry.
   - Any `failed: post-deploy-unhealthy` → print red summary, ask user to inspect the container.

7. **Abort.** User types "stop watching" or interrupts → orchestrator preserves scratch state, prints resume hint (`/watch --resume`), exits.

## Failure classification

See [signatures.md](signatures.md). Three buckets — `api_functionality` (escalate), `infra_transient` (diagnose then apply, guard same-signature), `build_deploy` (diagnose then apply). Default when nothing matches: `build_deploy`.

## Deployable manifest

This skill ships no service list. The manifest is repo-local, at
`.agents/watch/deployables.md` — gitignored, because it names internal hosts and
goes stale whenever deploy topology moves. [manifest.md](manifest.md) defines its
shape and how to derive one for a repo that has none.

## Subagent contract

See [subagent.md](subagent.md). Input fields, 9-step flow, return format, /diagnose invocation template.

## Health verify commands

See [verify.md](verify.md). Per-surface commands + timeout thresholds.

## Caveats

See [caveats.md](caveats.md). Metered builds, read-only SSH, picking the right host, shared workflows, parked workflows, `vercel --json` broken, skipped-build-is-a-pass, lockfile drift, silent module-load 500s, shared-endpoint transients, token redaction, atlas-first.

## Red flags — STOP

If ANY of these fire mid-loop, stop immediately and surface to user. Do not push, do not commit, do not "keep trying".

- `/diagnose` about to plan, or a subagent about to edit, a file whose path does not start with a manifest `paths` prefix, a shared-library prefix the manifest declares, or the repo lockfile.
- Log tail matches an `api_functionality` regex but subagent proposes a code change anyway.
- `/diagnose` plans, or the fix step applies, an edit to any `.env*` file, or to a compose/deploy file at a secret or env line.
- Second attempt hits the SAME `infra_transient` signature.
- About to run any SSH command other than `docker ps`, `docker compose ps`, or `tailscale status`.
- About to run `git push --force`, `git push --force-with-lease`, `git commit --no-verify`, `git rebase -i`, or `git reset --hard`.
- About to spend a second metered build without a successful local build.
- Log tail contains what looks like a JWT / PAT / API key — abort injection into any prompt, redact per [caveats.md](caveats.md), retry.

## Rationalization table

| Excuse | Reality |
|--------|---------|
| "Just rerun both, they're all deploys" | Deploys fail for different reasons. Classify each log tail before deciding action. |
| "The test failure is probably a flaky test — rerun" | Test failures on a deploy workflow are `api_functionality` by default. Escalate. Do not rerun. |
| "Local verify is overkill, I'll just push" | Each real build on a metered surface costs money. Local first is mandatory. |
| "The fix is trivial, I can edit the handler quickly" | Handler edits are out of scope. Return `escalate: api-change`. |
| "Second SSH failure is probably just the same transient" | Two identical transients = real infra outage. Do not burn budget. |
| "I'll add `--no-verify` to skip the flaky commit hook" | Never. Fix the hook. |
| "The compose file is fine, let me tweak the .env instead" | Env files are out of scope for `/watch`. Return `escalate: scope-exceeded`. |
