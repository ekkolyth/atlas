# Subagent contract

One subagent per **watched surface** per wave. `subagent_type: general-purpose`. Each subagent polls its own surface; the orchestrator advances when every subagent in the wave has returned or failed.

Usually that is one subagent per deployable. The exception is a shared workflow —
where several deployables ride one run, they get **one** subagent for the whole
run, with `deployable` set to the comma-joined list. Why, in
[manifest.md](manifest.md#shared-workflows).

## Input contract

Orchestrator passes these fields to the subagent's prompt. Values come from the
repo-local manifest; none are hardcoded in this skill.

| field                | shape                                          | source              |
|----------------------|------------------------------------------------|---------------------|
| sha                  | short sha                                      | HEAD                |
| deployable           | manifest row name, or comma-joined for a shared run | manifest       |
| workflow_file        | workflow filename, or a `(sentinel)`           | manifest            |
| deploy_host          | host key, when the repo has more than one      | manifest            |
| compose_group        | server directory owning the compose file       | manifest            |
| service_name         | container name to filter on                    | manifest            |
| health_check         | the resolved command for this surface          | verify.md           |
| dependencies_ready   | `{ <dep>: ready \| failed \| blocked }`        | orchestrator state  |
| cross_app_context    | `{ <dep>: { …fields per surface } }`           | orchestrator probe  |
| retry_budget         | integer                                        | manifest            |
| attempt_number       | integer, 1-based                               | scratch state       |
| last_signature       | matched pattern or null                        | scratch state       |

`deploy_host` must be passed, never inferred — a health check against the wrong
machine reports the container missing and looks like a failed deploy.

`compose_group` is the server directory, which is **not** always the service
name: one group can hold several services under different names.

## Standing rules

Diagnosing and applying are two steps of one fix, so these three bind both. Each
is established **once**, before step 5, and holds until the subagent returns —
none of them is a step of the `/diagnose` call that step 6 then inherits by
reusing its template.

- **Redaction.** Run the sed from
  [caveats.md](caveats.md#redact-tokens-before-repair) over the log tail the
  moment step 3 pulls it. Every later reader starts from that redacted copy — the
  `/diagnose` prompt, any probe output the apply step reads back, the `notes` of
  the return JSON. After step 3 there is no unredacted tail in scope.
- **atlas digest.** One `/atlas-recall --files` per attempt, over the touched
  files. Prepend the digest to the `/diagnose` prompt at step 5, and read it again
  before the first edit at step 6 (`consult-atlas-first`). No-op where the project
  has no atlas.
- **Path scope.** The allowed set is the deployable's manifest `paths`, plus the
  shared-library prefixes the manifest declares, plus the repo lockfile — nothing
  else, on either step. It is handed to `/diagnose` as an input (the template's
  *Files in scope*) so the plan is bounded as it is written, and re-checked at
  step 6 against the actual diff, because a returned plan is untrusted input and
  the apply step is the last gate before a file changes. Either check failing →
  `escalate: scope-exceeded`.

## Steps

1. **Watch its surface** until terminal state:
   - GH: `gh run list --workflow=<workflow_file> --json databaseId,status,conclusion,headSha | jq '.[] | select(.headSha == "<sha>")'`, then `gh run view <id> --json status,conclusion,jobs` until `status == "completed"`.
   - Vercel: `vercel ls 2>&1 | head` and match the deployment for this sha.
   - EAS: `eas build:list --json --limit 5 --platform <platform> | jq '.[] | select(.gitCommitHash | startswith("<sha>"))'`. If no build exists for this sha yet, trigger it via the repo's own build script for that deployable, and respect the metered-build budget from `caveats.md`.
2. **On success** → step 9 (post-success verify) → return `ready`.
3. **On failure**: pull logs.
   - GH: `gh run view <id> --log-failed | tail -100`.
   - Vercel: `vercel logs <deployment_url>` (last 100 lines).
   - EAS: `eas build:view <build_id> --json` for the log URL, then `curl -s <url> | tail -100`.
4. **Classify** the log tail against `signatures.md` regexes in order: `api_functionality` → `infra_transient` → `build_deploy` → default `build_deploy`.
   - `api_functionality` match → return `escalate: api-change`.
   - Same-signature guard: if `last_signature == matched_pattern` AND category is `infra_transient` → return `failed: infra-outage:<pattern>`.
5. **Invoke /diagnose** with the scoped prompt shape in `## /diagnose invocation prompt template` below, its fields filled from the standing rules above. `/diagnose` returns a root cause and a fix-shaped plan; it changes no code.

   `/diagnose` ends by stopping for a user to approve the plan. There is no user inside this subagent, and waiting would hang the wave. That gate is satisfied here by the standing rules, the template's rules of engagement, and the "Stop and hand back when" list in [SKILL.md](SKILL.md). Read the plan against those and proceed; escalate rather than wait.

6. **Apply the plan yourself.** Don't invoke `/repair`: it commits and dispatches a whole-branch review, and `/watch` owns both. Read [standalone repair](../repair/references/standalone.md) and run its applicable safeguards inline. `/watch` owns the ordering, so not every step survives the transplant. **This table is the whole of the boundary** — nothing in standalone repair binds here except through a row, and nothing here overrides a row:

   | `/repair` step | here |
   |---|---|
   | Preconditions — a fix-shaped plan exists | satisfied by step 5's return. No plan, or a plan with no code change → the no-actionable-plan branch below. |
   | 1. Learn the test process | as written, once per subagent. |
   | 2. Go red | as written where the surface has a test. Where it has none, say so out loud and substitute the written manual verification that step calls for — never silently. |
   | 3. Fix, minimally | as written: every hunk is the fix or its test. Opportunities noticed on the way are collected into `notes`, never acted on. |
   | 4. Green, and stay green | the reproduction from row 2 must pass; step 7's local verify stands in for the full-suite pass, since a deploy fix is proved by the build that was failing. Run the repo's suite too where one covers the touched files. |
   | Root-cause fidelity | as written, and it is a hard stop: code contradicting the diagnosis sends you back to step 5, never into a second theory. |
   | 5. Review | **replaced** by the path-scope check in the standing rules plus step 7. Never dispatch a whole-branch review from inside a watch subagent. |
   | 6. Commit | **replaced** by step 8. Committing here would ship a fix step 7 has not verified, and leave step 8 an empty index. `/watch`'s ordering wins. |
   | 7. Report | **replaced** by the return JSON below. |

   **No actionable plan.** `/diagnose` may legitimately return no code change — an `infra_transient` cause is often just a rerun (see [signatures.md](signatures.md#infra_transient)). Skip the rest of this step and steps 7–8 entirely; increment `attempt_number`, set `last_signature` to the just-matched pattern, and restart at step 1 to rerun the surface. Exhausting `retry_budget` this way returns `failed:<signature>` as usual. Never run `git commit` with nothing staged.

   **Scope re-check** (when there IS a diff): run the standing rules' path-scope check against every touched path. Outside the set → `escalate: scope-exceeded`, even where `/diagnose` planned it.

7. **Local verify** (see `caveats.md`):
   - Metered remote build → run the same build locally with the same profile, e.g. `eas build --local --profile <profile> --platform <platform> --non-interactive --output /tmp/local-verify-$(date +%s).tar.gz`. Second local failure → `failed: expo-verify-exhausted`.
   - Dockerfile touched → `docker build -f <file> <context>` locally.
   - Build config / package manifest touched → the repo's typecheck task for that package.
   - Workflow YAML touched → `actionlint .github/workflows/<file>`.
   - Config-only edit (compose env wiring) → skip.
8. **Commit + push** — only when step 6 produced a diff. Confirm with `git status --porcelain` first; nothing staged means step 6 took the no-actionable-plan branch, so skip straight back to step 1.
   - Commit through the `commit` skill, scoped `[<deployable>]`.
   - Push: plain `git push` on current branch. This is authorized by the `/watch` carve-out in `git-workflow.md`. Never `--force`, never `--force-with-lease`. If a hook blocks the push, stop and return `escalate: push-blocked` with the push command for the user to run.
   - Increment `attempt_number`, set `last_signature` to the just-matched pattern (for the next attempt's same-signature guard), restart at step 1.
9. **Post-success surface verify** via `verify.md` for the deployable's `surface`. `Up` (container), `● Ready` (vercel), the deploy line (convex-cli), asset present (gh-release), `finished` (eas). Pass → `ready`. Fail → `failed: post-deploy-unhealthy`.

## Return format

Subagent's final output MUST be a single JSON object:

```json
{
  "deployable": "<name>",
  "sha": "<sha>",
  "final_attempt": 2,
  "return": "ready",
  "commits_landed": ["abc1234"],
  "notes": "1-line summary"
}
```

`return` ∈ `"ready"` | `"failed:<signature>"` | `"blocked:<dep>"` | `"escalate:<reason>"`.
`<reason>` ∈ `api-change` | `scope-exceeded` | `expo-verify-exhausted` | `infra-outage:<sig>` | `gh-queue-stuck` | `gh-job-stuck` | `eas-timeout` | `post-deploy-unhealthy`.

## /diagnose invocation prompt template

One invocation only, at step 5. There is no follow-on call — step 6 applies the
returned plan inline. Fill the atlas digest, the redacted tail, and the in-scope
paths from the standing rules; the rules of engagement below bind step 6 as well,
so read them again before touching a file.

```text
You are being invoked by the /watch skill's <deployable> subagent.

atlas digest:
<output of /atlas-recall, or empty if no atlas>

Deployable: <deployable>
Attempt: <attempt_number>/<retry_budget>
GH run: <gh_run_url> (if applicable)
Failure signature category: <category>
Failure signature matched: <pattern>
Failure tail (last 100 lines, tokens redacted):
<log_excerpt>

Files in scope for this fix — plan only inside these. A task naming anything
else cannot be applied and comes straight back as "escalate: scope-exceeded",
so bound the plan rather than leaving it to be caught:
- <manifest paths for this deployable>
- <shared-library prefixes declared in the manifest>
- the repo lockfile (always allowed)

Cross-app context (dependencies of this deployable):
<cross_app_context, JSON>

Rules of engagement:
- Fix must stay inside build/deploy scope: Dockerfile, docker compose,
  .github/workflows/*, tsconfig referenced by the build only, EAS profile
  config, hosting config, package manifest.
- Lockfile diffs are expected and correct when an install runs. Do not treat
  lockfile churn as scope-exceeded.
- Do NOT touch app logic, API contracts, Convex schemas/mutations/queries,
  route handlers, security config, tests that pass today.
- If the root cause requires app-logic change, return "escalate: api-change".

Follow /diagnose's phases and return the root cause plus a fix-shaped plan.
Change no code, and do not stop to wait for approval — the /watch subagent
applies the plan itself and owns the commit. Returning "no code change needed,
rerun the surface" is a valid plan when the cause is transient.
```
