Every repo's `tools/dev-stack.md` maps its own scripts to these operations, and each mapped command meets this contract.

### `tools/dev-stack.md`

```yaml
---
domain: dev-stack
approved: docker compose           # the tool, as in every tools entry
# one key per operation; the value is the exact command, run from the worktree root
up: bun run stack:up
down: bun run stack:down
status: bun run stack:status
reap: bun run stack:reap           # optional
alternatives: [tilt]               # optional
reason: "…why the alternatives lost"  # optional
---
<usage notes: which services start, which APIs run in fixture mode, known gaps,
and a link to the dev-stack contract>
```

- Each operation key is optional. An unmapped operation is not available to
  agents.
- Keys are flat, one per line, so the guard reads them with `grep '^up:'`; no
  YAML parser is needed.
- Session hooks run `reap` and `down` only while the entry matches the hash
  recorded at install in `.agents/hooks/dev-stack.sha256`.
- Compatibility: existing tools entries use `domain`, `approved`,
  `alternatives`, `reason`; `tools/issue-tracker.md` already adds a `project`
  key a skill reads, so extra keys fit the existing format.

### The CLI contract each mapped command meets

```ts
type Running    = { exitCode: 0; env: Record<string, string> } // stdout: only KEY=value lines, e.g. APP_URL=…, DATABASE_URL=…
type Failed     = { exitCode: 1; service: string; logTail: string[] } // stderr line 1: failing service; then its last 50 log lines
type NotRunning = { exitCode: 3 } // the standard "not running" status code

// up:     Running | Failed
//         starts this worktree's stack, or reuses it if already up;
//         applies pending migrations to this worktree's database on every run,
//         reused or not, before printing; never runs past its timeout (default 90s)
// down:   exit 0, even when nothing is running
// status: Running | NotRunning
// reap:   exit 0; removes agent stacks older than a max age (default 4 hours)
//         across all worktrees; one removed stack name per stdout line
```

How a repo meets these (container labels, port choice, the per-worktree
database, the stack cap, fixture mode for quota-limited APIs) is the repo's
business and not part of the contract.
