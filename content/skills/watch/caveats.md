# Caveats

Known pitfalls the orchestrator and subagents must respect. Repo-agnostic —
anything naming a specific host, service, or credential belongs in the
repo-local manifest, not here.

### Metered builds are real money — local-verify gates the second build

Some build surfaces charge per run. Treat those as metered: the manifest gives
them a low `retry_budget` (2 is the sane default), and a local build must pass
before a second paid one is spent.

Sequence:

1. First real build → fails → `/diagnose` → apply the plan (subagent.md step 6).
2. Local verify BEFORE the second real build, using the same profile the remote
   build uses.
3. Local passes → trigger second real build.
4. Local fails → rerun `/diagnose` on the LOCAL log and apply again. No credit
   spent.
5. Second local fail OR second real fail → `failed: expo-verify-exhausted`.

Build only the platforms the repo actually ships. Speculatively building another
target burns budget for nothing.

### Host SSH is read-only

Sanctioned commands: `docker ps`, `docker compose ps`, `tailscale status`.
Never: `docker exec`, `docker restart`, `docker stop`, `cat`, `less`, editing
files, environment writes, `sudo`. A fix requiring remote state change → return
`escalate: scope-exceeded`.

This holds on every host equally. A host being renamed, moved, or reprovisioned
changes nothing about what `/watch` may run on it.

### More than one host — pick the right target

Where a repo deploys across several machines, the manifest's surface target says
which one. Read it before opening any connection. A check against the wrong host
reports the container missing, which is indistinguishable from a failed deploy
and sends `/diagnose` after a phantom.

### Shared workflows — one run, several deployables

A workflow may cover several deployables, building each conditionally and
shipping them in one job. Dispatch one subagent per **run**, not per deployable,
or several subagents will repair the same log tail into conflicting fixes. See
[manifest.md](manifest.md#shared-workflows).

### Parked workflows produce no run

A workflow whose jobs are gated off starts nothing when its paths are touched.
Skip those rows at enumeration; waiting on them just ages into a false
`gh-queue-stuck`.

### A skipped push-deploy is a success

Where hosting gates builds per project, most pushes legitimately produce no new
deployment for most projects. Absence is not a hang. See
[verify.md](verify.md#vercel).

### `vercel ls --json` is broken on some CLI versions

The `--json` flag fails on older CLIs. Parse the human table instead. Check the
installed version before assuming the JSON path works.

### Lockfile drift may be expected

Some package managers have a broken frozen-lockfile check that rejects a
lockfile the same tool just wrote. Where a repo documents that, never add a
frozen flag to an install command, and treat lockfile churn as an expected part
of the fix rather than scope-exceeded. Check the repo's own rules before
deciding a lockfile diff is wrong.

### Serverless module-load errors can 500 silently

Some platforms swallow exceptions thrown at module init and return a generic 500
for every route in the failed module, with empty logs. A deploy failure with a
500 and no useful log tail is the signature. Classifier defaults to
`build_deploy`.

`/diagnose` changes no code, so it cannot run this probe — it can only plan it.
The probe belongs to the apply step (subagent.md step 6): return a literal
response from the first line of a suspect handler, redeploy, and read which way
it goes. That isolates module-load from handler. It is a diagnostic edit, so
revert it before the fix is committed at step 8 — a probe left in the diff is a
probe that ships.

### Shared endpoint — treat overlapping failures as one outage

Deployables on the same host share one connection endpoint. Two of them failing
with the same connection error at overlapping timestamps is one outage — don't
diagnose and fix it twice. Check the host column first: two failures on one
host are one outage; failures on two different hosts are two.

### Redact tokens before repair

Log tails may include masked CI inputs but also unmasked tokens in build output.
Redaction is a standing rule of the subagent rather than a step of the diagnose
call, so it covers diagnosing and applying alike: the tail is redacted where it
is pulled, and every later reader sees only that copy — the `/diagnose` prompt,
the apply step's probe output, the return notes. See
[subagent.md](subagent.md#standing-rules).

```bash
sed -E 's/(eyJ[A-Za-z0-9._-]{20,})/<REDACTED-JWT>/g; s/(ghp_[A-Za-z0-9]{20,})/<REDACTED-PAT>/g; s/(sk-[A-Za-z0-9_-]{20,})/<REDACTED-KEY>/g; s/(github_pat_[A-Za-z0-9_-]{20,})/<REDACTED-GHPAT>/g'
```

### atlas first

Also a standing rule, for the same reason: one `/atlas-recall` per attempt, read
by both halves of the fix (see `consult-atlas-first` and
[subagent.md](subagent.md#standing-rules)). No-op if the project has no atlas.
