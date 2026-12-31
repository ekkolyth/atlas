# Deployable manifest

`/watch` is repo-agnostic. It carries no list of services, hosts, workflows, or
credentials — those differ per repo and would be stale the moment they shipped.
This file defines the **shape** of a manifest; the repo supplies the contents.

## Where the manifest lives

Resolve in this order and stop at the first hit:

1. **The atlas** — a `context/` entry with `kind: reference` describing deploy
   topology. Resolve the atlas at `<repo-root>/.atlas/`, then
   look for an entry whose `trigger` or `appliesTo` covers deploys. This is the
   preferred home: it is where the project already keeps decisions and
   constraints, so `/atlas-recall` surfaces the same facts to `/diagnose`,
   `/triage`, and `/implement` instead of them living only inside this skill.
2. **`.agents/watch/deployables.md`** — a standalone fallback for repos with no
   atlas.
3. **Derive it** — see [Bootstrapping](#bootstrapping).

Whichever file holds it, it is repo-local: it names internal hosts and services,
and it goes stale whenever deploy topology moves. Keep it out of anything that
ships. The atlas is [tracked by default](../atlas-init/references/entry-format.md#tracking),
so an entry there gets committed with those names in it.

**If nothing is found**, derive it once, show the user the table, and offer to
write it into the atlas. Say in the offer whether git tracks the atlas, because a
tracked entry commits the host names. If the user doesn't want that, write it to
`.agents/watch/deployables.md` and check that git ignores the file. Never guess silently — a wrong manifest sends health
checks at the wrong host and reports phantom failures.

## Row schema

| column | required | meaning |
|---|---|---|
| `deployable` | yes | Stable short name. Referenced by dep edges and scratch state. |
| `paths` | yes | Comma-separated path prefixes. A touch under any of them marks the deployable affected. |
| `gh_workflow` | yes | Workflow filename, or a parenthesized sentinel for surfaces with no workflow (`(auto)`, `(none — /watch triggers)`). |
| `surface` | yes | One of the surface types below. Parameterized as `<type>(<target>)` where the type needs a target. |
| `retry_budget` | yes | Max repair attempts. Metered surfaces (paid builds) should be low. |
| `parked` | yes | `yes` when the workflow exists but its jobs are gated off. Parked rows are skipped, never waited on. |

Optional columns a repo may add, consumed verbatim by the subagent contract:
`deploy_host`, `compose_group`, `service_name`.

## Surface types

Generic. A repo maps its own targets onto these.

| type | deployed by | verified by |
|---|---|---|
| `container(<host>/<service>)` | compose over SSH, or equivalent | container reports running and not restarting |
| `vercel` | push-triggered, per-project build gating | newest deployment reports ready |
| `convex-cli` | a CLI invocation inside its workflow | the deploy line appears in the workflow log |
| `gh-release` | artifact attached to a release | expected asset present and newer than the sha |
| `eas` | a metered remote build service | build reports finished |

Add a type only when an existing one genuinely doesn't fit. Each new type needs
a matching verify recipe in [verify.md](verify.md).

## Rules the manifest must encode

These are the failure modes that make a manifest worth having. A repo's manifest
is wrong if it doesn't answer them.

### Which host

A repo may deploy to more than one machine. When it does, the surface target
must name which one, and the subagent must be handed that value rather than
inferring it. A health check aimed at the wrong host reports the container
missing, which is indistinguishable from a failed deploy.

### Shared workflows

Several deployables may ride one workflow run — a per-service filter decides
which artifacts build, then a single job ships them together.

When that happens, dispatch **one** subagent per *run*, not per deployable.
Several subagents repairing the same log tail produce conflicting fixes. And a
shared run is green only when the whole run is green: a passing build job for
one service doesn't clear the others if the deploy job failed.

Record the grouping in the manifest so the orchestrator can collapse rows before
scheduling.

### Parked rows

A workflow whose jobs are gated off produces **no run at all**. Waiting on one
ages into a false `gh-queue-stuck` after the queue threshold. Skip parked rows at
enumeration and name them in the plan:

```
sha <sha> — <n> deployables affected (<m> parked, skipped: <names>)
```

Re-read the gating condition before flipping a row back.

### Skipped builds are successes

An unaffected project producing no deployment is a pass; [verify.md](verify.md#vercel) owns the check.

### Server paths are not service names

Where a deploy ships a compose file, the directory on the server is usually the
compose **group**, which may hold several services under different names, and the
file may be renamed in transit. Record the group and the filename; don't derive
either from the service name.

## Dependency edges

List them as `<deployable> → <dep>`. The orchestrator topologically sorts on
these to build waves.

Mark any edge whose dep is parked. Such an edge is real but unsatisfiable — the
dependent deploys fine and degrades at runtime. That is expected, not a deploy
failure, and must not trigger `/diagnose`.

Distinguish build-time edges (one artifact is compiled into another) from
runtime edges (one service calls another). Both constrain wave order; only
runtime edges affect health.

## Shared-path rule

A touch under a shared library affects every deployable that consumes it. List
those prefixes in the manifest. Treating them as affecting everything is the
safe default — over-watching costs a poll cycle, under-watching misses a break.

Note any package whose build output is embedded in another artifact; a touch
there affects the embedding deployable too, even with no import edge.

## cross_app_context field defs

Per surface type, the concrete facts the orchestrator pre-fetches before
dispatching a subagent. Facts are values, never instructions — never "check X".

| surface | fields |
|---|---|
| `container(*)` | `{ container_status, live_url, host }` |
| `vercel` | `{ deployment_url, build_duration_s }` |
| `convex-cli` | `{ deploy_url, latest_sha, functions_list }` |
| `gh-release` | `{ tag, asset_names }` |
| `eas` | `{ build_id, install_url }` |

## Bootstrapping

To derive a manifest for a repo that has none:

1. List workflow files and read each one's `paths:` trigger and deploy step.
   Note which deployables share a run, and which jobs are gated off.
2. Find push-deployed projects by their hosting config, and note any
   build-gating command.
3. Find compose stacks and read the service names out of each file — they often
   differ from the directory name.
4. Read the build tool's task graph for build-time edges between packages.
5. Identify shared library paths every deployable consumes.

Show the table. Ask before writing. The user knows which rows are parked and
which host owns what; the repo alone won't always say.

Write the result into the atlas when the project has one — `/atlas-init context` with
`kind: reference` and a trigger naming deploys. That way the next skill to need
these facts finds them through `/atlas-recall` rather than rediscovering them,
and the discussion happens once per project instead of once per session.
