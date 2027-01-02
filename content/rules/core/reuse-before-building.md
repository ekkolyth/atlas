---
description: "Search for what already exists before writing new code, resolve in a fixed order, and place new work where it can be reused — without letting a short diff shorten the reading."
alwaysApply: true
---

# Reuse before building

## Search before you write

Before writing new code, go look for what already exists. Grep for the helper,
the type, the pattern, the constant — in this package and in its siblings.
Re-implementing something that lives a few files over is the most common form of
slop, and it survives review because the new code reads fine on its own.

## Resolution order

Stop at the first rung that holds:

1. **The framework the project is built on.** Use what it provides, the way its
   documentation says: its initializer, project layout, router, ORM,
   migrations, sessions, validation, and testing. Read that documentation, and
   any instructions or skills the framework installs in the project, before
   designing. A new project starts from the framework's official initializer.
   Replacing, wrapping, or working around something the framework provides
   needs the user's approval first, with the reason. Read the recorded tool
   choices (rung 2) before deciding that this rung holds: a recorded choice is
   that approval, so follow it. Where the project already uses a
   replacement with no record, don't add the framework's version beside it: ask
   which one to use.
2. **The project's recorded tool choices.** Where a project records an approved
   dependency per domain — validation, forms, http client, orm, testing — follow
   that record. It is a decision already made.
3. **What is already installed, or already written in this codebase.**
4. **The standard library.**
5. **A native platform feature** — a built-in element or API over a library, a
   database constraint over application code.
6. **An already-installed dependency.**
7. **A new dependency**, and never without explicit approval (see
   `general-behavior`).

When the choice is genuinely live, ask rather than deciding — and default toward
what the recorded tool choice says.

## Place new work where it can be reused

When you do write something new, decide where it belongs before you write it. A
helper buried in the app that happened to need it first is invisible to the next
caller, who then writes it again. If a second consumer is plausible, put it in
the shared package — or, in a single-project repo, the shared module. The goal is
to grow the shared surface over time, not to avoid writing code.

## Never simplified away

Validation at a trust boundary the change actually crosses, error handling that
prevents data loss the change could actually cause, security measures, accessibility
basics, and anything the user explicitly asked for. Reuse and minimalism never
override these.
