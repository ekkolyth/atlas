---
"@ekkolyth/atlas": patch
---

`pr-review` now rates a clear breach of a written rule, or a test proven to pass without the behavior it guards, as Important, so expect more Important findings. It lists defects the change didn't cause separately, and says whether each serious finding was confirmed by a run or by reading.

`pr-feedback` fixes every path that reaches a finding's cause, not only the one the reviewer named. It and `implement` run the `secure` skill on work that crosses a trust boundary.

A new `async-results` rule covers late responses, double taps, and lists that change, and the Go and TypeScript testing rules load the `testing` skill.

`pr-feedback` also reads the comments on the PR conversation, and a reply to a finding it didn't fix now starts with `Incorrect:` or `Against the plan:`.
