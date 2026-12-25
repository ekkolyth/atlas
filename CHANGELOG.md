# @ekkolyth/atlas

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
