---
"@ekkolyth/atlas": patch
---

`pr-merge` now adds a "Before merging" section to the release PR only when someone has to do something before the merge, and each item says what breaks if they skip it. The merge-commit reminder is gone, so remember to land release PRs with a merge commit: a squash or rebase merge leaves every child PR open.
