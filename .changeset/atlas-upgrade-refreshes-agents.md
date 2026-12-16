---
"@ekkolyth/atlas": patch
---

`atlas upgrade` now also reinstalls the global skills and sub-agents for the recorded harnesses when `~/.atlas.config.json` is behind the latest release, and `atlas sync` points at `atlas upgrade` for that case. Temporary and staging folders are named after atlas instead of `ekko-cfg`, and the sync and install reports put blank lines between sections.
