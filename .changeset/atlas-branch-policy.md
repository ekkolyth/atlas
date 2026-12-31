---
"@ekkolyth/atlas": minor
---

If your repo has an `.agents/atlas/` folder, run `/atlas-migrate` after `atlas sync`, and add `.atlas/credentials/` to `.gitignore`. The repo atlas now lives in a top-level `.atlas/`, which git tracks by default with only `.atlas/credentials/` ignored. `atlas sync` reads and writes `.atlas/.atlas.config.json` and no longer reads `.agents/atlas/.atlas.config.json`. It also no longer moves `.claude/atlas/credentials/`; `/atlas-migrate` does that.

`/atlas-init` now does all the atlas writing. The `/atlas-vision`, `/atlas-update`, `/atlas-modeling`, `/atlas-tools`, and `/atlas-cleanup` commands are removed; use `/atlas-init vision`, `context`, `vocabulary`, `tools`, and `cleanup` instead. If your atlas README still names the old commands, run `/atlas-migrate` to rewrite them.

In a repo with no atlas, plain `/atlas-init` now writes entries from the existing docs and code without asking, then reports what it wrote. For the guided setup, run `/atlas-init interview`.

A new atlas entry, `tools/branch-policy.md`, records which branch PRs target, what each long-lived branch accepts, how it merges, and how release PRs move. `pr` and `pr-merge` follow it. To add it to an existing atlas, run `/atlas-init tools branch-policy`; without it, both skills choose the base as before.

`pr-feedback` and `pr-merge` now fix Minor and Nit findings like any other, and leave one unfixed only when you decided so. `pr` and `pr-merge` no longer mistake a merged release PR for an open one.

`/atlas-init interview` asks far fewer questions. It drafts entries from your docs and code and shows one list per pass to keep, edit, or drop, and a single `/atlas-init context`, `vocabulary`, or `tools` entry is drafted the same way. A new `vision.md` has six sections instead of eight; an existing one keeps its headings.

`blueprint`, `changeset`, and `ticket` can now start without the command being typed. The `wiki` skill is removed.
