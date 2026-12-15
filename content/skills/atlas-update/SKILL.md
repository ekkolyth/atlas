---
name: atlas-update
description: "[atlas] use when creating or editing an atlas context entry — a decision, pitfall, constraint, or reference"
argument-hint: "[title] — start a new or existing entry from this title"
---

Creates or edits one `context/<kind>/<slug>.md` entry — the atlas surface for decisions, pitfalls, constraints, and references, filed in a folder named for its kind. Reach for it right after a decision gets made, an incident gets understood, or a hard constraint surfaces, not weeks later from memory. Scope stays narrow: skip anything already visible from the code, already written down in `.claude/rules/` or the repo's tracked `README.md`, or that's just a fact rather than a choice with a reason behind it — the atlas exists for what a fresh reader genuinely couldn't derive on their own. Every write overwrites the target file in place; there's no separate history field to maintain by hand, because git already carries whatever came before once the atlas opts into tracking.

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.
- An atlas at the resolved location (`$ATLAS/README.md` present). Missing → **offer a dirty init** rather than stopping: ask once whether to scaffold one, and on yes run the structure-only procedure in `atlas-init`'s **Dirty init — scaffolding mid-conversation** section, then carry straight on with the write below. On no, drop the atlas write, finish the rest of the task, and don't ask again this session. Never send the user away to run `/atlas-init` and come back.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`. `$ATLAS/README.md` missing → take the dirty-init path from the precondition above before continuing.

### 2. Collect title, kind, body

- **Title** — `/atlas-update <title>` supplies it directly; don't re-ask. Bare `/atlas-update` asks for it.
- **Kind** — always ask, never infer it. One of `decision | pitfall | constraint | reference` — see Kind guidance below. The answer also decides the folder the file lands in, so it has to be settled before anything gets written.
- **Body** — the prose. When the current conversation already contains the substance (a decision just got made, an incident just got explained), draft the body from that and show it back for confirmation instead of asking the user to retype what they just said. Otherwise, ask.
- Ask about `trigger` for every new entry — skip only if the user explicitly declines. Ask about `appliesTo` / `relatedTerms` / `url` only when the entry's nature makes one obviously relevant — see When to add optional fields below.
- **Check the candidate against the vision.** `$ATLAS/vision.md` present → judge whether this entry diverges from what it says. Divergence → propose a `tension:` one-liner naming it, for the user to confirm, edit, or drop. **The entry lands either way** — divergence is never grounds to reject, water down, or reshape it; an entry at odds with the vision is exactly what a future reader most needs surfaced. No vision doc → no check, no field.

### 3. Generate the slug

Kebab-case the title — lowercase, collapse every run of non-alphanumeric characters to a single `-`, trim leading/trailing `-`. The slug is derived from `title` and nothing else, so a slug that says something the title doesn't means one of the two is wrong. Show the generated slug and let the user override it before anything gets written.

The slug has to be unique across the whole `context/` surface, not just inside the kind folder this entry is headed for — links resolve by slug alone. Check every kind folder (`context/**/<slug>.md`) before settling on one; a collision in a different folder is still a collision.

### 4. Edit-vs-create branch

Search every kind folder for the slug — `$ATLAS/context/**/<slug>.md` — not just the folder this entry's kind points at. An existing entry may sit under a different kind than the one just chosen, and that's still the same entry.

- **Exists** → this is an edit. Read its current frontmatter and body, show them, and ask what changes — any subset of title, kind, trigger, appliesTo, relatedTerms, url, body. Two ways the path can move, and both mean write-then-delete rather than leaving a second file behind: the title changes enough to change the slug, or the **kind** changes, which relocates the file into a different kind folder under the same slug.
- **Missing** → this is a new entry. Before writing, scan the titles under `$ATLAS/context/**/*.md` — every kind folder, since a near-duplicate written under a different kind is exactly the sort this catches — for a close match to the same concept under different wording. A real match → say so, and offer to edit that file instead of forking a near-duplicate (see [the entry format](../atlas-init/references/entry-format.md)'s forbidden patterns).

### 5. Write the file

The path is `$ATLAS/context/<kind>/<slug>.md`, where `<kind>` is the value settled in step 2. Create the kind folder if this is its first entry; leave the other four uncreated. The `kind` field still goes in the frontmatter — the folder mirrors it rather than replacing it, and the two must agree.

Full frontmatter every time — this is an overwrite, not a patch:

```yaml
---
title: Short human title
kind: decision | pitfall | constraint | reference
trigger: when designing a form     # optional
appliesTo:                          # optional
  - "apps/web/**/*.tsx"
relatedTerms:                       # optional
  - budget-entry
url: https://internal.docs/x        # optional
tension: violates X — because Y     # optional — divergence from vision.md
---

# {title}

Prose body.
```

`title` and `kind` are the only required fields. Include `trigger`, `appliesTo`, `relatedTerms`, `url`, or `tension` only when actually supplied — omit the key rather than writing an empty string or an empty list. No history field, ever.

### 6. Report

State what happened — created or edited, the path, the slug. If the atlas is git-tracked (the `.gitignore` carve-out from [the entry format](../atlas-init/references/entry-format.md) is in place), name `/commit` as the next step; an overwrite nobody commits leaves no trail even on a tracked atlas. Untracked atlas (the default) → nothing to commit, the file itself is the only copy.

## Kind guidance

| Kind | Pick it when |
|---|---|
| `decision` | a non-obvious architecture / design choice was made, and there's a tradeoff worth explaining |
| `pitfall` | something surprising already happened — a footgun, an incident, a bug whose root cause isn't obvious from the code |
| `constraint` | a hard requirement is shaping what's buildable — compliance, contract, cost cap, deadline |
| `reference` | this is a pointer to an external system whose purpose isn't obvious from its name alone — including a person or team whose ownership decides scope, when that's not visible from an org chart |

None of the four fitting is a real answer too — a convention belongs in `.claude/rules/`, a fact already covered by the repo's tracked `README.md` isn't atlas material either, and a plain fact visible from the code doesn't belong in the atlas at all. Say so instead of forcing a kind.

## When to add optional fields

- **`trigger`** — a one-line phrase naming when it's relevant (`"when designing a form"`, `"when editing convex/http.ts"`). This is what `atlas-recall` and the working skills that call it (`/implement`, `/diagnose`, `/review`) match against to auto-surface the entry. Add one to every entry unless the user explicitly declines — an entry with no `trigger`, no `appliesTo`, and no `relatedTerms` is invisible to auto-consultation, findable only by browsing its kind folder directly.
- **`appliesTo`** — file globs (`"apps/web/**/*.tsx"`). Add when the entry is scoped to a real part of the tree — a pitfall in one file, a constraint on one service — so `atlas-recall` can match it against the files a task actually touches.
- **`relatedTerms`** — vocabulary slugs. Add when the entry's body leans on a term that already has, or is about to get, a `vocabulary/<slug>.md` entry. Every slug listed must resolve to a real file, so write the vocabulary entry first (`/atlas-modeling`) rather than guessing a slug that doesn't exist yet.
- **`url`** — where an agent goes to read more: an internal docs site, a package registry page, a Swagger UI, a dashboard, an upstream repo. Most natural on `kind: reference`, but any entry may carry one — a `pitfall` pointing at the upstream bug report is a good use. Anything that needs a token to reach pairs with an entry in `credentials/` instead of inlining the secret here — put the link in `url`, the credential in `credentials/creds.json`, never both in one place.
- **`tension`** — a one-liner naming how the entry diverges from `$ATLAS/vision.md` (`"violates advisory-only: blocks merge on secrets because compliance requires it"`). Proposed by the vision check in step 2, confirmed by the user — never invented without a vision doc to diverge from. `atlas-recall` prints it on every match, and `/atlas-cleanup` flags it when a vision rewrite strands it.

## Forbidden patterns

- Writing to `context/` when `$ATLAS/README.md` doesn't exist — that's `/atlas-init`'s job.
- Forking a second file for a concept that already has one. Edit the existing file in place.
- Writing the entry flat at `context/<slug>.md` instead of `context/<kind>/<slug>.md`, or scaffolding kind folders this write doesn't need.
- Checking only the target kind folder for a collision or a near-duplicate. Search `context/**` — an entry filed under a different kind still owns its slug.
- Leaving the old file behind when a kind change relocates an entry. Write the new path, delete the old one.
- A `kind` outside the four allowed values, including a retired one (`fact`, `convention`, `doc`, `dependency`, `stakeholder`) — see [the entry format](../atlas-init/references/entry-format.md).
- An `updates:` / `update:` history field, or any hand-maintained audit trail, on any entry. There isn't one — git is the only history mechanism.
- `relatedTerms` slugs that don't resolve to a real `vocabulary/<slug>.md` file.
- A `url` with a token or key embedded in the query string or path. Put the credential in `credentials/creds.json` and the bare link in `url`.
- Rejecting, softening, or reshaping an entry because it diverges from the vision — divergence gets a `tension:` line, never a veto.
- Writing a `tension:` line no user confirmed, or one with no `vision.md` to diverge from.
- Touching `vocabulary/` or `tools/` — those are `/atlas-modeling` and `/atlas-tools`.
- Retiring or deleting an entry here — that's `/atlas-cleanup`'s job, not this skill's.
