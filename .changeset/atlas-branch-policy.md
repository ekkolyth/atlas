---
"@ekkolyth/atlas": minor
---

The repo atlas now lives in a top-level `.atlas/` folder, and git tracks it by default. To move a repo that has an atlas in `.agents/atlas/` or `.claude/atlas/`, run `atlas upgrade`, then `atlas sync`, then `/atlas-migrate`.

Every repo that syncs needs `.atlas/credentials/` in its `.gitignore`. `atlas sync` now also writes a `.gitignore` inside that folder, which keeps `creds.json` out of commits on every branch in your checkout. That file never reaches a fresh clone, so without the root line a commit from one can include tokens. `/atlas-migrate` adds it, and `/atlas-init` tells you when it is missing.

`atlas sync` reads and writes `.atlas/.atlas.config.json` and no longer reads `.agents/atlas/.atlas.config.json`, so the first sync after the upgrade asks for your harnesses again. If you pass them as flags, pass your ecosystems too, or their rules are left out. Sync also no longer moves `.claude/atlas/credentials/`; `/atlas-migrate` does that.

`/atlas-init` now does all the atlas writing. The `/atlas-vision`, `/atlas-update`, `/atlas-modeling`, `/atlas-tools`, and `/atlas-cleanup` commands are removed; use `/atlas-init vision`, `context`, `vocabulary`, `tools`, and `cleanup` instead. If your atlas README still names the old commands, run `/atlas-migrate` to rewrite them.

In a repo with no atlas, plain `/atlas-init` now writes entries from the existing docs and code without asking, then reports what it wrote. For the guided setup, run `/atlas-init interview`. It asks far fewer questions than before: it drafts entries from your docs and code and shows one list per pass to keep, edit, or drop. A single `/atlas-init context`, `vocabulary`, or `tools` entry is drafted the same way. A new `vision.md` has six sections instead of eight; an existing one keeps its headings.

A new atlas entry, `tools/branch-policy.md`, records which branch PRs target, what each long-lived branch accepts, how it merges, and how release PRs move. `pr`, `pr-merge`, and `pr-review` follow it. To add it to an existing atlas, run `/atlas-init tools branch-policy`; without it, they choose the base as before.

`pr-feedback` now also fixes failing CI checks on the PR. It runs the failing job's test, lint, typecheck, or build command on your machine, and when that command can't run there, it pushes the fix unverified and says so. Fixes for review comments are still verified before the push.

`pr-feedback` and `pr-merge` now fix Minor and Nit findings like any other, and leave one unfixed only when you decided so. `pr`, `pr-merge`, and `pr-feedback` no longer mistake a merged PR for an open one.

`ticket` can now rewrite an existing ticket when you ask, and file unrelated bugs or review findings as separate tickets. Each ticket opens with the problem in plain words. `/architecture` can file the candidates you pick as tickets.

`blueprint`, `changeset`, and `ticket` can now start without the command being typed. The `wiki` skill is removed.

`/investigate` is now `/research`. The next `atlas install` or `atlas upgrade` removes the old skill.
