---
description: "No generator residue in anything committed — no attribution trailers, no changelog voice, no scratch files in the repo."
alwaysApply: true
---

# Leave no residue

Committed work should read as if a careful engineer wrote it, because that is the
standard — not because anything is being concealed. Generated output has a
recognisable residue: attribution nobody asked for, ceremony where a sentence
would do, comments restating the line beneath them. All of it is noise, and it
survives in the repository long after the session that produced it.

- **No tool or assistant attribution in anything committed** — commit messages,
  code, comments, PR descriptions. No `Co-Authored-By` trailer. Who or what
  helped write a change is not information the next reader needs; what changed
  and why is. A trailer naming a tool is a line of every future `git log` spent
  on nothing. This codebase is not a place for free advertisement.
- **No changelog voice.** Verbose, ceremony-heavy, marketing phrasing — "adopts
  X + Y parity", "comprehensive refactor", a bulleted feature tour on a two-line
  fix — is padding, and it buries the one sentence that mattered. Terse and
  ordinary (see the `commit` skill).
- **No comments that restate the code.** See `comment-style`: a comment earns its
  line by carrying what the code cannot — a why, a constraint, a bound. Narrating
  what the next line plainly does is the most common residue of all.
- **Working artifacts are not project documentation.** Specs and plans belong in
  the atlas `.atlas/docs/`, and are committed when the atlas is tracked. In a repo
  with no atlas, put them where it already keeps them, or ask. Scratch notes
  belong in the run folder under `.agents/logs/` (see the `atlas-log` skill).
  Never start a new place for either in `docs/` or anywhere else the repository
  publishes. They are the by-product of doing the work, not a deliverable, and
  shipping them makes a reader hunt for which documents are real.
- **The agent config directory is gitignored.** Never `git add` anything under it.
  Local rules stay local unless the repo has deliberately opted a path into
  tracking. The atlas lives outside it, in `.atlas/`, and is tracked by default.
- **Credentials never enter the repository or a transcript.** Local test and build
  credentials live in the atlas `credentials/` directory — scaffolded empty, never
  overwritten, never committed, and never echoed into a log, a transcript, or a
  tool result. Read a value in-shell and write it straight to its destination. A
  repo that tracks its atlas must list `.atlas/credentials/` in `.gitignore`
  (see the `atlas-init` skill's `references/entry-format.md`), or committing the atlas commits the tokens.
