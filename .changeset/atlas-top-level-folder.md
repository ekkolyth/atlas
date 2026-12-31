---
"@ekkolyth/atlas": patch
---

The repo atlas moves from `.agents/atlas/` to a top-level `.atlas/`, and is git-tracked by default with only `.atlas/credentials/` ignored. `atlas sync` reads and writes `.atlas/.atlas.config.json` and scaffolds credentials in `.atlas/credentials/`. `/atlas-migrate` moves an existing `.agents/atlas/` to `.atlas/`.
