# Health verify commands

Read-only. No writes. No env-file reads. No credential-adjacent operations. Any
command that can return credential-shaped output must be redacted before it goes
into a prompt (see `caveats.md`).

Placeholders in angle brackets come from the repo-local manifest
([manifest.md](manifest.md)). This file never hardcodes a host, user, service, or
path.

## container

Read `<host>`, `<service>`, and `<group>` from the deployable's surface and
columns. When a repo deploys to more than one machine, `<host>` is the one thing
you must not guess — a check against the wrong host reports the container
missing and looks exactly like a failed deploy.

Primary — container up:

```bash
ssh -o ConnectTimeout=20 <user>@<host> "docker ps --filter name=<service> --format '{{.Status}} {{.State}}'"
```

Passes iff output contains `Up` and does NOT contain `Restarting` or `Exited`.

Deep look — full compose state. Take the directory and filename from the
manifest; a deploy pipeline may rename the compose file in transit, and the
directory is usually the compose group rather than the service:

```bash
ssh -o ConnectTimeout=20 <user>@<host> "docker compose -f <compose-path> ps --format json"
```

Optional connectivity spot-check, where the hosts sit on a private mesh:

```bash
ssh -o ConnectTimeout=20 <user>@<host> "tailscale status | grep <host>"
```

A container reporting `Up` while the service still 502s at the edge is a routing
fault, not a container fault — check the reverse proxy's config for that
hostname. Proxies that request a certificate per configured hostname often park
fragments for services that aren't running; a parked route will never serve, no
matter how healthy the container is.

## vercel

```bash
timeout 30 vercel ls 2>&1 | head -6
```

Locate the newest deployment. Passes iff its Status column shows `● Ready`.

**A skipped build is a pass.** Where a repo gates builds per project, an
unaffected project produces no new deployment at all. Treat "no deployment for
this sha, previous one still ready" as success — otherwise every push produces a
spurious timeout for each project it didn't touch.

Check whether the repo's gating command *builds on uncertainty*. Most do: when
they can't resolve a base sha they build anyway. An unexpected build is then
correct behavior, not a bug.

`vercel ls --json` is broken on some CLI versions — parse the plain human table
instead. See `caveats.md`.

## convex-cli

Convex deploys ride inside their workflow. Success = the workflow log contains
the deploy line:

```bash
timeout 30 gh run view <run_id> --log 2>&1 | grep -c '✓ Deploy complete'
```

Passes iff count `≥ 1`. `0` → treat as a `build_deploy` failure and route to
`/diagnose` even though the workflow's outer status says `success`.

## gh-release

```bash
timeout 30 gh release view --json tagName,assets
```

Passes iff the expected asset is present and its `updatedAt` is newer than the
pushed sha's commit time.

## eas

```bash
timeout 30 eas build:list --json --limit 5 --platform ios --status finished
```

Match the most recent build for the deployable's production profile whose
`gitCommitHash` starts with the pushed sha. Passes iff `status == "finished"`.

Build profiles can change the target platform. If a repo ships more than one
Apple platform from one project, the profile is what distinguishes them, and it
is baked in at **build** time — resubmitting an artifact built under the wrong
profile stays broken. Rebuild rather than repairing icons, entitlements, or the
Info.plist when a submit is rejected for platform-shaped reasons.

## Timeout thresholds

Applied at the subagent level.

- GH run stuck `queued` > 30 min → `failed: gh-queue-stuck`.
- GH job stuck `in_progress` > 20 min → `failed: gh-job-stuck`.
- Metered remote build > 45 min → `failed: eas-timeout`.
- Any single `ssh` invocation: 20s hard timeout via `ssh -o ConnectTimeout=20`.
- Any CLI poll: 30s hard timeout via `timeout 30 …`.
- Command timeout = treat surface as unknown, retry next poll cycle.

A parked deployable never produces a run — skip it at enumeration rather than
letting it age into `gh-queue-stuck`. See
[manifest.md](manifest.md#parked-rows).
