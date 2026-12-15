---
name: atlas-modeling
description: "[atlas] use when creating or editing an atlas vocabulary entry — pinning a canonical term and the names to avoid"
argument-hint: "[term] — start a new or existing entry from this term"
---

Creates or edits one `vocabulary/<term-slug>.md` entry — the atlas surface that pins a concept to one canonical name and lists the names that should never replace it. Reading the vocabulary is a one-line habit any skill can do (`atlas-recall`, or a plain `ls vocabulary/`); this skill is for the moment the vocabulary itself needs to change — a term surfaces with two spellings in the same conversation, a codebase read turns up the same idea under three different names, or a new concept is important enough that a canonical spelling is worth fixing before drift starts. Scope stays narrow: a term nobody's confused about doesn't need an entry, and a synonym mentioned once in passing isn't the same as a name being systematically reintroduced. Every write overwrites the target file in place; there's no separate history field to maintain by hand, because git already carries whatever came before once the atlas opts into tracking.

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.
- An atlas at the resolved location (`$ATLAS/README.md` present). Missing → **offer a dirty init** rather than stopping: ask once whether to scaffold one, and on yes run the structure-only procedure in `atlas-init`'s **Dirty init — scaffolding mid-conversation** section, then carry straight on with the write below. On no, drop the atlas write, finish the rest of the task, and don't ask again this session. Never send the user away to run `/atlas-init` and come back.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`. `$ATLAS/README.md` missing → take the dirty-init path from the precondition above before continuing.

### 2. Collect term, canonical, avoid, appliesTo

- **Term** — `/atlas-modeling <term>` supplies it directly; don't re-ask. Bare `/atlas-modeling` asks for it.
- **Canonical** — always ask. This is the fix: what to call the concept instead of `term` or anything in `avoid`. **Challenge a term that's ambiguous, misleading, or non-idiomatic** before writing it down — name the concern and propose a clearer canonical alternative rather than transcribing the first label offered. A user calling the agent that manages review agents a *review coordinator* is worth pushing back on: name the ambiguity, propose *review orchestrator*, write only what the user confirms after that.
- **Avoid** — ask which other names should never be reintroduced. Optional — skip if the user has nothing to add.
- **AppliesTo** — ask only when the term is scoped to part of the tree, not project-wide — see When to set `appliesTo` below.
- **Definition** — the prose body: when to use `canonical`, when not to, what distinguishes it from the names in `avoid`. When the current conversation already surfaced the distinction (a term just got disambiguated, a codebase read just turned up the collision), draft it from that and show it back for confirmation instead of asking the user to retype what they just said. Otherwise, ask.
- **Vision check** — `$ATLAS/vision.md` present → judge whether the term diverges from the vision's own language (a canonical name the vision contradicts, or vice versa). Divergence → propose one line naming it for the definition body (this surface has no `tension:` frontmatter key — that's context-only), for the user to confirm, edit, or drop. **The entry lands either way.**

### 3. Generate the slug

Kebab-case `term` — lowercase, collapse every run of non-alphanumeric characters to a single `-`, trim leading/trailing `-`. The slug is derived from `term` specifically, not `canonical` — generating it from the wrong field leaves the filename naming something other than the term the entry defines. Show the generated slug and let the user override it before anything gets written.

### 4. Edit-vs-create branch

Check whether `$ATLAS/vocabulary/<slug>.md` already exists:

- **Exists** → this is an edit. Read its current frontmatter and body, show them, and ask what changes — any subset of `term`, `canonical`, `avoid`, `appliesTo`, definition. If the edit changes `term` enough that the slug changes too, write the new slug's file and delete the old one — never leave two files for one entry.
- **Missing** → this is a new entry. Before writing, scan `$ATLAS/vocabulary/*.md` for a `term` or `canonical` close to the same concept under different wording. A real match → say so, and offer to edit that file instead of forking a near-duplicate (see [the entry format](../atlas-init/references/entry-format.md)'s forbidden patterns).

### 5. Write the file

Full frontmatter every time — this is an overwrite, not a patch:

```yaml
---
term: budget entry
canonical: subscription entry
avoid: [bill, subscription, expense]      # optional
appliesTo:                                 # optional
  - "apps/web/**"
  - "packages/core/**"
---

Definition. When to use, when not to.
```

`term` and `canonical` are the only required fields. Include `avoid` or `appliesTo` only when actually supplied — omit the key rather than writing an empty list. No history field, ever.

### 6. Report

State what happened — created or edited, the path, the slug. If the atlas is git-tracked (the `.gitignore` carve-out from [the entry format](../atlas-init/references/entry-format.md) is in place), name `/commit` as the next step; an overwrite nobody commits leaves no trail even on a tracked atlas. Untracked atlas (the default) → nothing to commit, the file itself is the only copy.

## When to add a vocabulary entry

- **Two names, one concept** — the codebase or the conversation calls the same thing by more than one name (`bill`, `subscription`, `expense` all meaning the same recurring budget line). Pick the one to keep as `canonical`, record the rest in `avoid`.
- **A name is being systematically avoided** — reviews or conversation keep steering away from a word without it ever landing in the atlas. Give the replacement term an entry (or add to one that exists) so the ban is discoverable, not just remembered.
- **A new concept needs a canonical spelling** — nothing's ambiguous yet, but the concept is central enough that letting contributors invent their own name for it would just manufacture the ambiguity later.

None of these fitting is a real answer too — a term nobody's confused about, or a synonym mentioned once in passing, doesn't need an entry. Say so instead of forcing one.

## When to set `appliesTo`

- Add file globs when the term only means something inside part of the tree — a word that's domain-specific to one app or package, not project-wide. `atlas-recall` matches `appliesTo` against the files a task actually touches, the same as it does for context entries.
- Skip it for a term that applies everywhere. An absent `appliesTo` means "no scope restriction," not "unfinished" — don't pad it with a wildcard just to have something there.

## Forbidden patterns

- Writing to `vocabulary/` when `$ATLAS/README.md` doesn't exist — that's `/atlas-init`'s job.
- Forking a second file for a term that already has one. Edit the existing file in place.
- Generating the slug from `canonical` instead of `term`. The filename names the term being disambiguated, not the name it resolves to.
- Transcribing the first term the user offers without challenging one that's ambiguous, misleading, or non-idiomatic.
- An empty-list `avoid: []` or `appliesTo: []` instead of omitting the key entirely.
- A `tension:` frontmatter key — that field is context-only; a vision-divergence note lives in the definition body here.
- Rejecting a term because it diverges from the vision — divergence gets named in the body, never used as a veto.
- An `updates:` / `update:` history field, or any hand-maintained audit trail, on any entry. There isn't one — git is the only history mechanism.
- Touching `context/` or `tools/` — those are `/atlas-update` and `/atlas-tools`.
- Retiring or deleting an entry here — that's `/atlas-cleanup`'s job, not this skill's.
