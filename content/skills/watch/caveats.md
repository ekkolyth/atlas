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

### Shared workflows, parked rows, skipped builds

One subagent per shared run, parked rows skipped at enumeration: see [manifest.md](manifest.md#shared-workflows). A skipped push-deploy is a pass: see [verify.md](verify.md#vercel).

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
set -o pipefail    # keeps the exit code of the command being piped
<command> 2>&1 | sed -E -f <(cat <<'SED'
s/-----BEGIN [A-Z ]*PRIVATE KEY-----.*-----END [A-Z ]*PRIVATE KEY-----/<REDACTED-PRIVATE-KEY>/g
/-----BEGIN [A-Z ]*PRIVATE KEY-----/,/-----END [A-Z ]*PRIVATE KEY-----/d
s/eyJ[A-Za-z0-9._-]{20,}/<REDACTED-JWT>/g
s/(gh[opsur]_|github_pat_)[A-Za-z0-9_-]{20,}/<REDACTED-GITHUB>/g
s/(^|[^A-Za-z0-9])(sk-|[sr]k_(live|test)_)[A-Za-z0-9_-]{20,}/\1<REDACTED-KEY>/g
s/npm_[A-Za-z0-9]{20,}/<REDACTED-NPM>/g
s/(AKIA|ASIA)[A-Z0-9]{16}/<REDACTED-AWS>/g
s/xox[abeprs]-[A-Za-z0-9-]{10,}/<REDACTED-SLACK>/g
s#(://[^:/@[:space:]]*:)[^@/[:space:]]+@#\1<REDACTED>@#g
s/((TOKEN|SECRET|PASSWORD|PASSWD|API_?KEY|token|secret|password|passwd|api_?key)["']?(=|: *["'])["']?)[^[:space:]"'&]{8,}/\1<REDACTED>/g
SED
)
```

The filter knows common token formats only. A secret scanner's log prints the
secret it found in whatever format it has, so from that log keep only the rule,
file, and line, for example with `grep -oE`, and never the matched text.

### atlas first

Also a standing rule, for the same reason: one `/atlas-recall` per attempt, read
by both halves of the fix (see `consult-atlas-first` and
[subagent.md](subagent.md#standing-rules)). No-op if the project has no atlas.
