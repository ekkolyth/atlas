---
"@ekkolyth/atlas": patch
---

`learn` now saves lessons and teaching notes as markdown under `.atlas/learn/<topic>/` in your repo, and no longer needs EkkoOS. It doesn't read topics you already saved in EkkoOS.

Agents now use what your project's framework provides before building their own. Replacing a framework feature needs your approval, and an atlas `tools/` entry counts as approval. Plan review and `pr-review` report hand-built framework features that have none.

`contract-first` no longer asks for a `testdata/contracts/` folder or shared schemas. It uses the framework's mechanism, then the atlas `tools/` entry, then what the repo already uses, then asks you.
