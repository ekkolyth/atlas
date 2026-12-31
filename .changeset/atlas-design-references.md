---
"@ekkolyth/atlas": patch
---

A small label above a heading is no longer allowed: the typography rule and the `design` skill drop the eyebrow, so remove them from existing sections. Form fields now always need a visible label, and marketing headlines may go up to `text-7xl`.

`design` now covers motion, component states, accessibility, performance, charts, marketing copy, and native iOS and Android screens. Calm stays the default; more color, shadow-only or border-only edges, and other fonts are documented as pivots a project records in its atlas.

New commands: `atlas design search <words>` searches the style, palette, and font tables that ship with `design`, and `atlas design copy-check <file>` counts the patterns of model-written copy in a page.

New skill: `ux-critique` judges whether a rendered screen works for its users and hands the fixes to `design`.
