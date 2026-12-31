---
"@ekkolyth/atlas": minor
---

Shipped rules now sit in a folder named for their ecosystem, and rules every repo gets are in `core/`. Installed paths change to match, such as `.claude/rules/core/writing.md`, so update any doc or local rule that names an old path.

Run `atlas upgrade` before `atlas sync`, because an older CLI can't install this release. The first `atlas upgrade` replaces the CLI and then fails on an unknown `lua` field; run it again to finish.

If `atlas sync` warns that `.opencode/opencode.json` exists with your own settings, update the rule paths in its `instructions` list by hand. The old paths point at files the sync has moved.

Lua is now its own ecosystem, picked with `--lua`. Pick it on your next sync to keep the Lua rule: choose `lua` when `atlas sync` asks, or pass `--lua` with the ecosystem flags you already use.

The async-results, combobox, form-validation, and mobile component-style rules now install only with `--react`.

Hooks built on TanStack Query return `{ data }` in every example, matching the written rule. Hook, text color, class-merging, and file-naming guidance each live in one rule instead of several.
