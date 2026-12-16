---
"@ekkolyth/atlas": patch
---

`atlas sync` records the repo's release and harnesses in `.agents/atlas/.atlas.config.json` instead of the repo root, and no longer refuses to run in the home directory. A root `.atlas.config.json` from an earlier sync is not read; delete it.
