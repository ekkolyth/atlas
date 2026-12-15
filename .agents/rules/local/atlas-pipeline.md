---
paths:
  - "content/**"
  - "src/**"
  - "cli/**"
  - ".agents/rules/**"
  - ".claude/rules/**"
  - ".codex/**"
---

# Atlas Build Pipeline

Read this before editing a shipped rule, skill, or agent.

## Source and build

`content/<kind>/` is the authored source. Run `bun run build` after editing. The build emits gitignored `dist/`. It writes nothing into this checkout's harness directories.

| Content | Authored path |
| --- | --- |
| Shipped rules | `content/rules/` |
| Shipped skills | `content/skills/` |
| Shipped agents | `content/agents/` |
| atlas local rules | `.agents/rules/local/` |

A fresh clone has no `dist/`, so build before running anything that reads it.

## Installing

A release (`v<version>` tag, cut by `release.yml` after a merged changeset bumps `package.json`) is what `atlas install` and `atlas sync` install. The committed source alone is not.

- `atlas install` writes skills, sub-agents, and OpenCode commands under `~`, and records them in `~/.atlas.config.json`.
- `atlas sync` writes rules, root `AGENTS.md`, the `.agents/rules/local/` mirrors, and `.opencode/opencode.json` into the current directory. It records the release and harnesses it installed in `.atlas.config.json` at the repo root, which is meant to be committed.

Installed files are real copies, never symlinks. Never hand-edit a file installed from `dist/`; edit `content/` and install again.

## Boundaries

- Only `content/` is authored for cross-project rules. Local rules belong in `.agents/rules/local/` and are tracked here.
- The tarball and `export-claude.ts` exclude the local layer. Do not ship one repo's local rules to another.
- `.agents/atlas/` is the shared context home, always at that path. Credentials under `.agents/atlas/credentials/` are private and ignored.
- `.codex/rules/*.rules` are Codex execution policy files; the Markdown installer leaves them intact.
