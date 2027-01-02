---
"@ekkolyth/atlas": patch
---

Rules and skills now put the project's framework first. `reuse-before-building` starts its order with the framework, and replacing something it provides needs your approval. `dream`, `spec`, and `blueprint` read the framework's documentation before designing, and a new project's first task is the framework's official initializer. `blueprint`'s plan review and `pr-review` report anything hand-built that the framework provides.

`contract-first` no longer tells agents to add a `testdata/contracts/` folder or shared schemas. It uses the framework's own way, then the atlas `tools/` entry, then what the repo already uses, then asks you. The committed-sample procedure moved into the `testing` skill.
