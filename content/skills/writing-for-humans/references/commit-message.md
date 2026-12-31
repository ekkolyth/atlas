# Commit message

Read the repository's enforced format first: the `commit-msg` hook, any `commitlint` config, and the last twenty subjects. Where a repo mandates a shape — Conventional Commits, a ticket-key prefix, a gerrit `Change-Id` — use it; the hook rejects anything else. Otherwise the format is `[scope] short description`:

- `[scope]` — lowercase, optional when nothing fits. In a multi-app monorepo (`apps/*` or `projects/*` with 2+ entries) it names the app or package touched: `[web]`, `[api]`, `[ui]`. In a single-project repo it names the domain: `[deploy]`, `[auth]`, `[cli]` — never just the repo name.
- Description — lowercase, a concrete action and object, no trailing period.

✅ `[ui] rename report field-mapper to field-resolver` · `[messaging] send failed deliveries to the dead-letter queue` · `[deploy] add rollback script`
❌ `[preferences] clarify handler flow and environment` (vague verb, umbrella nouns) · `[preferences] keep queue topology in code` (policy, not a change) · `refactor(ui): rename FieldMapper module for clarity`

Derive the subject from the diff—not the task title, plan, or architecture vocabulary.

1. Finish this sentence in ordinary speech: "This change…"
2. Keep the concrete action and object. Add the required `[scope]`; lowercase it and remove the period.
3. Reject policy statements (`keep queue topology in code`), compressed labels (`dead-letter failed deliveries`), umbrella nouns (`flow`, `handling`, `topology`, `setup`, `environment`), vague verbs (`clarify`, `improve`, `update`, `configure`) that don't say what now happens differently, and file lists.
4. Read the result as something you would say to a teammate. If it sounds like a design note, ticket heading, or generated changelog, rewrite it before committing.

The subject is finished only when it names what now happens differently without requiring the reader to open the diff. `send failed deliveries to the dead-letter queue` passes; `dead-letter failed deliveries` does not.

Keep the final message to one line unless the _why_ is genuinely non-obvious. Never include attribution, tooling mentions, marketing language, or a Conventional Commits prefix unless the repository enforces one.
