# Vocabulary entries — `vocabulary/<term-slug>.md`

Creates or edits one `vocabulary/<term-slug>.md` entry — the atlas surface that pins a concept to one canonical name and lists the names that should never replace it. Reading the vocabulary is a one-line habit any skill can do (`atlas-recall`, or a plain `ls vocabulary/`); this file is for the moment the vocabulary itself needs to change — a term surfaces with two spellings in the same conversation, a codebase read turns up the same idea under three different names, or a new concept is important enough that a canonical spelling is worth fixing before drift starts. Scope stays narrow: a term nobody's confused about doesn't need an entry, and a synonym mentioned once in passing isn't the same as a name being systematically reintroduced. Every write overwrites the target file in place; there's no separate history field to maintain by hand, because git already carries whatever came before when the atlas is tracked, which is the default.

## Steps

### 1. Draft the entry

Draft every field below from the conversation and the code, then show the whole entry once, with its slug and path, for the user to approve or correct. Ask a question only for a field neither one settles, and write nothing before the user approves the draft.

Before showing the draft, run steps 2 and 3: build the slug and look for an existing entry or a near-duplicate. For an existing entry, start the draft from its current fields.

- **Term** — `/atlas-init vocabulary <term>` supplies it directly. Bare `/atlas-init vocabulary` asks for it.
- **Canonical** — this is the fix: what to call the concept instead of `term` or anything in `avoid`. **Challenge a term that's ambiguous, misleading, or non-idiomatic** — draft the clearer name as `canonical` and state the concern under the draft rather than transcribing the first label offered. A user calling the agent that manages review agents a *review coordinator* is worth pushing back on: name the ambiguity, draft *review orchestrator*, write only what the user confirms after that.
- **Avoid** — the other names for this concept that the conversation or the code used. Optional; when neither gives one, name `avoid` under the draft as missing, so the user can supply it when approving.
- **AppliesTo** — only when the term is scoped to part of the tree, not project-wide — see When to set `appliesTo` below.
- **Definition** — the prose body: when to use `canonical`, when not to, what distinguishes it from the names in `avoid`. When the current conversation already surfaced the distinction (a term just got disambiguated, a codebase read just turned up the collision), draft it from that instead of asking the user to retype what they just said. Otherwise, ask.
- **Vision check** — `$ATLAS/vision.md` present → judge whether the term diverges from the vision's own language (a canonical name the vision contradicts, or vice versa). Divergence → put one line naming it in the drafted definition body (this surface has no `tension:` frontmatter key — that's context-only), for the user to confirm, edit, or drop. **The entry lands either way.**

**Done when** the user has approved the draft, or the last draft re-shown after a correction.

### 2. Generate the slug

Kebab-case `term` — lowercase, collapse every run of non-alphanumeric characters to a single `-`, trim leading/trailing `-`. The slug is derived from `term` specifically, not `canonical` — generating it from the wrong field leaves the filename naming something other than the term the entry defines. The slug is part of the draft, so the user can change it there. When a correction changes the slug, run step 3 again on the new one, and show the draft again if that finds an existing entry or a near-duplicate.

### 3. Edit-vs-create branch

Check whether `$ATLAS/vocabulary/<slug>.md` already exists:

- **Exists** → this is an edit. Read its current frontmatter and body, and draft the edit from them: show what changes — any subset of `term`, `canonical`, `avoid`, `appliesTo`, definition — and keep every field the user didn't change. If the edit changes `term` enough that the slug changes too, write the new slug's file and delete the old one — never leave two files for one entry.
- **Missing** → this is a new entry. Before writing, scan `$ATLAS/vocabulary/*.md` for a `term` or `canonical` close to the same concept under different wording. A real match → say so, and offer to edit that file instead of forking a near-duplicate (see [the entry format](entry-format.md)'s forbidden patterns).

### 4. Write the file

Full frontmatter every time — this is an overwrite, not a patch.

Use the vocabulary schema in [the entry format](entry-format.md).

`term` and `canonical` are the only required fields. Include `avoid` or `appliesTo` only when actually supplied — omit the key rather than writing an empty list. No history field, ever.

### 5. Report

State what happened — created or edited, the path, the slug. If the atlas is git-tracked (the default; see [the entry format](entry-format.md)), name `/commit` as the next step; an overwrite nobody commits leaves no trail even on a tracked atlas. Untracked atlas (`.atlas/` in `.gitignore`) → nothing to commit, the file itself is the only copy.

## When to add a vocabulary entry

- **Two names, one concept** — the codebase or the conversation calls the same thing by more than one name (`bill`, `subscription`, `expense` all meaning the same recurring budget line). Pick the one to keep as `canonical`, record the rest in `avoid`.
- **A name is being systematically avoided** — reviews or conversation keep steering away from a word without it ever landing in the atlas. Give the replacement term an entry (or add to one that exists) so the ban is discoverable, not just remembered.
- **A new concept needs a canonical spelling** — nothing's ambiguous yet, but the concept is central enough that letting contributors invent their own name for it would just manufacture the ambiguity later.

None of these fitting is a real answer too — a term nobody's confused about, or a synonym mentioned once in passing, doesn't need an entry. Say so instead of forcing one.

## When to set `appliesTo`

- Add file globs when the term only means something inside part of the tree — a word that's domain-specific to one app or package, not project-wide. `atlas-recall` matches `appliesTo` against the files a task actually touches, the same as it does for context entries.
- Skip it for a term that applies everywhere. An absent `appliesTo` means "no scope restriction," not "unfinished" — don't pad it with a wildcard just to have something there.

## Forbidden patterns

- Writing to `vocabulary/` when `$ATLAS/README.md` doesn't exist — scaffold first, per [dirty init](dirty-init.md).
- Forking a second file for a term that already has one. Edit the existing file in place.
- Generating the slug from `canonical` instead of `term`. The filename names the term being disambiguated, not the name it resolves to.
- Transcribing the first term the user offers without challenging one that's ambiguous, misleading, or non-idiomatic.
- An empty-list `avoid: []` or `appliesTo: []` instead of omitting the key entirely.
- A `tension:` frontmatter key — that field is context-only; a vision-divergence note lives in the definition body here.
- Rejecting a term because it diverges from the vision — divergence gets named in the body, never used as a veto.
- An `updates:` / `update:` history field, or any hand-maintained audit trail, on any entry. There isn't one — git is the only history mechanism.
- Touching `context/` or `tools/` — those are [context](context.md) and [tools](tools.md).
- Retiring or deleting an entry here — that's [cleanup](cleanup.md)'s job.
