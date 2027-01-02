# @ekkolyth/atlas

## 0.4.2

### Patch Changes

- e3fe070: `learn` now saves lessons and teaching notes as markdown under `.atlas/learn/<topic>/` in your repo, and no longer needs EkkoOS. It doesn't read topics you already saved in EkkoOS.
  
  Agents now use what your project's framework provides before building their own. Replacing a framework feature needs your approval, and an atlas `tools/` entry counts as approval. Plan review and `pr-review` report hand-built framework features that have none.
  
  `contract-first` no longer asks for a `testdata/contracts/` folder or shared schemas. It uses the framework's mechanism, then the atlas `tools/` entry, then what the repo already uses, then asks you.

## 0.4.1

### Patch Changes

- df05c69: Remove small labels above headings from existing sections: the typography rule and `design` no longer allow them. Form fields always need a visible label, and marketing headlines may go up to `text-7xl`.
  
  `design` now also covers motion, states, accessibility, charts, marketing copy, and native screens. `brand-kit` derives its art direction from the product's audience.
  
  `atlas design search <words>` finds styles, palettes, and fonts. `atlas design copy-check <file>` counts patterns of model-written copy.
  
  Two new skills: `ux-critique` judges a rendered screen, and `writing-for-humans` sets how commits, PRs, changelog entries, release notes, and tickets are written.

## 0.4.0

### Minor Changes

- 7d77ed0: The repo atlas now lives in a top-level `.atlas/` folder, and git tracks it by default. To move a repo that has an atlas in `.agents/atlas/` or `.claude/atlas/`, run `atlas upgrade`, then `atlas sync`, then `/atlas-migrate`.
  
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
- f77054b: Shipped rules now sit in a folder named for their ecosystem, and rules every repo gets are in `core/`. Installed paths change to match, such as `.claude/rules/core/writing.md`, so update any doc or local rule that names an old path.
  
  Run `atlas upgrade` before `atlas sync`, because an older CLI can't install this release. The first `atlas upgrade` replaces the CLI and then fails on an unknown `lua` field; run it again to finish.
  
  If `atlas sync` warns that `.opencode/opencode.json` exists with your own settings, update the rule paths in its `instructions` list by hand. The old paths point at files the sync has moved.
  
  Lua is now its own ecosystem, picked with `--lua`. Pick it on your next sync to keep the Lua rule: choose `lua` when `atlas sync` asks, or pass `--lua` with the ecosystem flags you already use.
  
  The async-results, combobox, form-validation, and mobile component-style rules now install only with `--react`.
  
  Hooks built on TanStack Query return `{ data }` in every example, matching the written rule. Hook, text color, class-merging, and file-naming guidance each live in one rule instead of several.

## 0.3.2

### Patch Changes

- ac4be5d: `pr-review` now rates a clear breach of a written rule, or a test proven to pass without the behavior it guards, as Important, so expect more Important findings. It lists defects the change didn't cause separately, and says whether each serious finding was confirmed by a run or by reading.
  
  `pr-feedback` fixes every path that reaches a finding's cause, not only the one the reviewer named. It and `implement` run the `secure` skill on work that crosses a trust boundary.
  
  A new `async-results` rule covers late responses, double taps, and lists that change, and the Go and TypeScript testing rules load the `testing` skill.
  
  `pr-feedback` also reads the comments on the PR conversation, and a reply to a finding it didn't fix now starts with `Incorrect:` or `Against the plan:`.
  
  `pr-merge` now adds a "Before merging" section to the release PR only when someone has to do something before the merge, and each item says what breaks if they skip it. The merge-commit reminder is gone, so remember to land release PRs with a merge commit: a squash or rebase merge leaves every child PR open.

## 0.3.1

### Patch Changes

- 8eb8f64: Stop contract-first counting a TypeScript type shared across a plain `fetch` route as one definition. There, both sides import one schema that describes the JSON as sent, and a test parses the handler's real response with it; the TypeScript testing rule and the testing skill's T2 check now say the same. Step 5 now runs only the checks that work on the shape alone before building, and the producer's own tests are written while building the producer

## 0.3.0

### Minor Changes

- 534c997: `atlas install` and `atlas sync` now install only the language ecosystems you pick. Pass `--typescript`, `--react` (adds TypeScript), `--go`, `--rust`, or `--db`, or choose in the picker: `install` shows it in a terminal, and `sync` asks only when the repo has no recorded selection. Existing installs keep every ecosystem until you deselect one, and deselecting removes its skills and rules on the next run. A fresh install with no flags and no terminal installs core only.
  
  The writing-fragments, writing-shape, and writing-beats skills are removed, and the next `atlas install` or `atlas upgrade` deletes them.
  
  New skills: `changeset` drafts release notes from the branch diff and writes them after you approve, and `migration-guide` turns an update into a prompt another agent follows to adopt it in the repo that consumes it.
  
  `contract-first` now has both sides take their types from one definition: types the stack already shares first, an IDL second, a committed sample last.

## 0.2.4

### Patch Changes

- c2904d4: `atlas upgrade` now also reinstalls the global skills and sub-agents for the recorded harnesses when `~/.atlas.config.json` is behind the latest release, and `atlas sync` points at `atlas upgrade` for that case. Temporary and staging folders are named after atlas instead of `ekko-cfg`, and the sync and install reports put blank lines between sections.
- 573093a: Adds the `merge-config` skill, which merges one tool's config from several machines and its repo backup into one agreed file, one question per difference, then backs it up and gives merge steps for the other machines
- f99bc5e: Require worktrees to live in a gitignored `.worktrees/` folder at the repo root, never in a folder next to the repo

## 0.2.3

### Patch Changes

- 104ef28: `atlas sync` records the repo's release and harnesses in `.agents/atlas/.atlas.config.json` instead of the repo root, and no longer refuses to run in the home directory. A root `.atlas.config.json` from an earlier sync is not read; delete it.

## 0.2.2

### Patch Changes

- 5e368f1: Make dream present the design as behaviors with one decision each, in the user's own words, and keep file, function and field detail for the spec; approval is asked once for the whole design instead of after each section

## 0.2.1

### Patch Changes

- e73dafc: A plain `atlas sync` reinstalls when the record is current but the harness rules are missing, so a fresh clone or worktree no longer reports up to date with nothing installed

## 0.2.0

### Minor Changes

- 17744e0: `atlas init` is replaced by `atlas sync`, which records the repo's release and harnesses in `.atlas.config.json`

### Patch Changes

- c3dc61b: The atlas CLI colors its output consistently: a teal accent for prompts, versions, and help headers, green for success, yellow for warnings, red for the error prefix, and a colored agent picker that keeps its `> [x]` layout
- 39c475d: `atlas install`, `atlas init`, and `atlas upgrade` download releases over HTTPS from GitHub directly, so they no longer need the gh CLI installed or signed in

## 0.1.5

### Patch Changes

- b0f1c25: Seed tools/issue-tracker.md and tools/branch-naming.md in every atlas, with where tickets live, how to reach them, and the repo's branch naming convention
- 4f1ee8d: Split contract-first into "Agree the shape" and "Prove the wire boundary", rewrite the approval gate as five plain steps with the same coverage, fold the forbidden-patterns list into its sections and drop schema location, and point dream, spec, blueprint, implement and review at the rule instead of restating it
- b9bb0b1: Trim rules and skills to what agents can't infer and rewrite logging for any repo, have agents commit each finished change without waiting to be asked, add a /dev-stack skill that maps a repo's own up/down/status/reap scripts, add a guard plus Claude Code, Codex and OpenCode hooks that block raw dev servers, docker and migrations, and replace the never-start-services rule with running the stack through dev-stack commands

## 0.1.4

### Patch Changes

- 3d6921e: Add the pr-merge skill, which merges open PRs onto a staging branch and opens one release PR, and name /pr-merge in the git-workflow rule and the watch skill as a skill allowed to push

## 0.1.3

### Patch Changes

- fea6315: Ask decision questions through the harness question prompt, such as Claude Code's AskUserQuestion, with planning numbers and option letters kept in the question and labels, and fall back to Markdown questions where a harness has no prompt

## 0.1.2

### Patch Changes

- 7ccc316: Keep dream to one step per message with a one- or two-sentence seed, stop skill-required content from overriding the writing budget, and show data models as code blocks instead of tables

## 0.1.1

### Patch Changes

- 57076ff: Split the tanstack-start, tailwind, learn, nextjs, github-ci, atlas-init, convex, and postgres skills so SKILL.md keeps the steps every invocation needs and branch-only material moves to references/ files behind a pointer

## 0.1.0

### Minor Changes

- 6265b21: Add the canvas, atlas-log, design, ideas, brand-kit, and markup-from-image skills, and move run folders from .agents/scratch to .agents/logs (run /atlas-migrate to move existing ones)

### Patch Changes

- 8fb3858: Move ui-audit's R1–R7 checks into the design skill so UI is checked against them while it is written, and stop the tailwind skill recommending faded theme tokens
- 43b32aa: Drop vendored content: the agency agents move to content/agents, and the vendor:status and vendor:update scripts are removed
- f9de0f6: Add the testing skill, which applies testing-audit's failure mechanisms while a test is written or reviewed

## 0.0.31

### Patch Changes

- 9a5d8d7: Stop shipping the vendored miso skill, since miso installs its own

## 0.0.30

### Patch Changes

- b18ec8c: Require folder-based TanStack Start routes and forbid dot-separated or underscore-prefixed route files

## 0.0.29

### Patch Changes

- 78c18b7: Add the teach skill, skill tweaks

## 0.0.28

### Patch Changes

- cbbdb23: Update Skills
- 5584e5a: Skill tweaks, cli cleanup
