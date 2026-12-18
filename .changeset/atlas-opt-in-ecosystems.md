---
"@ekkolyth/atlas": minor
---

`atlas install` and `atlas sync` now install only the language ecosystems you pick. Pass `--typescript`, `--react` (adds TypeScript), `--go`, `--rust`, or `--db`, or choose in the picker: `install` shows it in a terminal, and `sync` asks only when the repo has no recorded selection. Existing installs keep every ecosystem until you deselect one, and deselecting removes its skills and rules on the next run. A fresh install with no flags and no terminal installs core only.

The writing-fragments, writing-shape, and writing-beats skills are removed, and the next `atlas install` or `atlas upgrade` deletes them.

New skills: `changeset` drafts release notes from the branch diff and writes them after you approve, and `migration-guide` turns an update into a prompt another agent follows to adopt it in the repo that consumes it.

`contract-first` now has both sides take their types from one definition: types the stack already shares first, an IDL second, a committed sample last. The no-attribution rule now says why: the codebase is not a place for free advertisement.
