---
"@ekkolyth/atlas": minor
---

Shipped rules now sit in a folder named for their ecosystem, and rules every repo gets are in `core/`. Installed paths change to match, such as `.claude/rules/core/writing.md`, so update any doc or local rule that names an old path.

Run `atlas upgrade` before `atlas sync`, because an older CLI can't install this release. The first `atlas upgrade` replaces the CLI and then fails on an unknown `lua` field; run it again to finish.

Lua is now its own ecosystem, picked with `--lua`. A repo with a recorded selection loses the Lua rule on its next sync. To keep it, run `atlas sync` with `--lua` and the ecosystem flags you already use.

The async-results, combobox, form-validation, and mobile component-style rules now install only with `--react`.

Hooks built on TanStack Query return `{ data }` in every example, matching the written rule. Hook, text color, class-merging, and file-naming guidance each live in one rule instead of several.
