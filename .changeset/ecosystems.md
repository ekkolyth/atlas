---
"@ekkolyth/atlas": minor
---

`atlas install` and `atlas sync` take `--typescript`, `--react`, `--go`, `--rust`, and `--db`, and install only the ecosystem skills and rules you select. `install` asks in a picker; `sync` asks only when the repo has no recorded selection. Deselecting an ecosystem removes its files on the next run. Existing installs keep every ecosystem until one is deselected. A fresh install with no flags and no terminal now installs core only.
