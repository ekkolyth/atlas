# Context entries — `context/<kind>/<slug>.md`

Creates or edits one `context/<kind>/<slug>.md` entry — the atlas surface for decisions, pitfalls, constraints, and references, filed in a folder named for its kind. Reach for it right after a decision gets made, an incident gets understood, or a hard constraint surfaces, not weeks later from memory. Scope stays narrow: skip anything already visible from the code, already written down in `.claude/rules/` or the repo's tracked `README.md`, or that's just a fact rather than a choice with a reason behind it — the atlas exists for what a fresh reader genuinely couldn't derive on their own. Every write overwrites the target file in place; there's no separate history field to maintain by hand, because git already carries whatever came before when the atlas is tracked, which is the default.

## Steps

### 1. Draft the entry

Draft every field below from the conversation, then show the whole entry once, with its slug and path, for the user to approve or correct. Ask a question only for a field the conversation doesn't settle, and write nothing before the user approves the draft.

Before showing the draft, run steps 2 and 3: build the slug and look for an existing entry or a near-duplicate. For an existing entry, start the draft from its current fields.

- **Title** — `/atlas-init context <title>` supplies it directly. Otherwise draft it.
- **Kind** — one of `decision | pitfall | constraint | reference` — see Kind guidance below. Draft the one that fits; when two fit, ask. The kind also decides the folder the file lands in.
- **Body** — the prose. When the current conversation already contains the substance (a decision just got made, an incident just got explained), draft the body from that instead of asking the user to retype what they just said. Otherwise, ask.
- **Trigger** — draft one for every new entry. Draft `appliesTo` / `relatedTerms` / `url` only when the entry's nature makes one obviously relevant — see When to add optional fields below.
- **Check the candidate against the vision.** `$ATLAS/vision.md` present → judge whether this entry diverges from what it says. Divergence → put a `tension:` one-liner naming it in the draft, for the user to confirm, edit, or drop. **The entry lands either way** — divergence is never grounds to reject, water down, or reshape it; an entry at odds with the vision is exactly what a future reader most needs surfaced. No vision doc → no check, no field.

**Done when** the user has approved the draft, or the last draft re-shown after a correction.

### 2. Generate the slug

Kebab-case the title — lowercase, collapse every run of non-alphanumeric characters to a single `-`, trim leading/trailing `-`. The slug is derived from `title` and nothing else, so a slug that says something the title doesn't means one of the two is wrong. The slug is part of the draft, so the user can change it there. When a correction changes the slug, run step 3 again on the new one, and show the draft again if that finds an existing entry or a near-duplicate.

The slug has to be unique across the whole `context/` surface, not just inside the kind folder this entry is headed for — links resolve by slug alone. Check every kind folder (`context/**/<slug>.md`) before settling on one; a collision in a different folder is still a collision.

### 3. Edit-vs-create branch

Search every kind folder for the slug — `$ATLAS/context/**/<slug>.md` — not just the folder this entry's kind points at. An existing entry may sit under a different kind than the one just chosen, and that's still the same entry.

- **Exists** → this is an edit. Read its current frontmatter and body, and draft the edit from them: show what changes — any subset of title, kind, trigger, appliesTo, relatedTerms, url, body — and keep every field the user didn't change. Two ways the path can move, and both mean write-then-delete rather than leaving a second file behind: the title changes enough to change the slug, or the **kind** changes, which relocates the file into a different kind folder under the same slug.
- **Missing** → this is a new entry. Before writing, scan the titles under `$ATLAS/context/**/*.md` — every kind folder, since a near-duplicate written under a different kind is exactly the sort this catches — for a close match to the same concept under different wording. A real match → say so, and offer to edit that file instead of forking a near-duplicate (see [the entry format](entry-format.md)'s forbidden patterns).

### 4. Write the file

The path is `$ATLAS/context/<kind>/<slug>.md`, where `<kind>` is the value settled in step 1. Create the kind folder if this is its first entry; leave the other four uncreated. The `kind` field still goes in the frontmatter — the folder mirrors it rather than replacing it, and the two must agree.

Full frontmatter every time — this is an overwrite, not a patch.

Use the context schema in [the entry format](entry-format.md).

`title` and `kind` are the only required fields. Include `trigger`, `appliesTo`, `relatedTerms`, `url`, or `tension` only when actually supplied — omit the key rather than writing an empty string or an empty list. No history field, ever.

### 5. Report

State what happened — created or edited, the path, the slug. If the atlas is git-tracked (the default; see [the entry format](entry-format.md)), name `/commit` as the next step; an overwrite nobody commits leaves no trail even on a tracked atlas. Untracked atlas (`.atlas/` in `.gitignore`) → nothing to commit, the file itself is the only copy.

## Kind guidance

| Kind | Pick it when |
|---|---|
| `decision` | a non-obvious architecture / design choice was made, and there's a tradeoff worth explaining |
| `pitfall` | something surprising already happened — a footgun, an incident, a bug whose root cause isn't obvious from the code |
| `constraint` | a hard requirement is shaping what's buildable — compliance, contract, cost cap, deadline |
| `reference` | this is a pointer to an external system whose purpose isn't obvious from its name alone — including a person or team whose ownership decides scope, when that's not visible from an org chart |

None of the four fitting is a real answer too — a convention belongs in `.claude/rules/`, a fact already covered by the repo's tracked `README.md` isn't atlas material either, and a plain fact visible from the code doesn't belong in the atlas at all. Say so instead of forcing a kind.

## When to add optional fields

- **`trigger`** — a one-line phrase naming when it's relevant (`"when designing a form"`, `"when editing convex/http.ts"`). This is what `atlas-recall` and the working skills that call it (`/implement`, `/diagnose`, `/review`) match against to auto-surface the entry. Draft one for every entry unless the user explicitly declines — an entry with no `trigger`, no `appliesTo`, and no `relatedTerms` is invisible to auto-consultation, findable only by browsing its kind folder directly.
- **`appliesTo`** — file globs (`"apps/web/**/*.tsx"`). Add when the entry is scoped to a real part of the tree — a pitfall in one file, a constraint on one service — so `atlas-recall` can match it against the files a task actually touches.
- **`relatedTerms`** — vocabulary slugs. Add when the entry's body leans on a term that already has, or is about to get, a `vocabulary/<slug>.md` entry. Every slug listed must resolve to a real file, so write the vocabulary entry first ([vocabulary](vocabulary.md)) rather than guessing a slug that doesn't exist yet.
- **`url`** — where an agent goes to read more: an internal docs site, a package registry page, a Swagger UI, a dashboard, an upstream repo. Most natural on `kind: reference`, but any entry may carry one — a `pitfall` pointing at the upstream bug report is a good use. Anything that needs a token to reach pairs with an entry in `credentials/` instead of inlining the secret here — put the link in `url`, the credential in `credentials/creds.json`, never both in one place.
- **`tension`** — a one-liner naming how the entry diverges from `$ATLAS/vision.md` (`"violates advisory-only: blocks merge on secrets because compliance requires it"`). Drafted by the vision check in step 1, confirmed by the user — never invented without a vision doc to diverge from. `atlas-recall` prints it on every match, and `/atlas-init cleanup` flags it when a vision rewrite strands it.

## Forbidden patterns

- Writing to `context/` when `$ATLAS/README.md` doesn't exist — scaffold first, per [dirty init](dirty-init.md).
- Forking a second file for a concept that already has one. Edit the existing file in place.
- Writing the entry flat at `context/<slug>.md` instead of `context/<kind>/<slug>.md`, or scaffolding kind folders this write doesn't need.
- Checking only the target kind folder for a collision or a near-duplicate. Search `context/**` — an entry filed under a different kind still owns its slug.
- Leaving the old file behind when a kind change relocates an entry. Write the new path, delete the old one.
- A `kind` outside the four allowed values, including a retired one (`fact`, `convention`, `doc`, `dependency`, `stakeholder`) — see [the entry format](entry-format.md).
- An `updates:` / `update:` history field, or any hand-maintained audit trail, on any entry. There isn't one — git is the only history mechanism.
- `relatedTerms` slugs that don't resolve to a real `vocabulary/<slug>.md` file.
- A `url` with a token or key embedded in the query string or path. Put the credential in `credentials/creds.json` and the bare link in `url`.
- Rejecting, softening, or reshaping an entry because it diverges from the vision — divergence gets a `tension:` line, never a veto.
- Writing a `tension:` line no user confirmed, or one with no `vision.md` to diverge from.
- Touching `vocabulary/` or `tools/` — those are [vocabulary](vocabulary.md) and [tools](tools.md).
- Retiring or deleting an entry here — that's [cleanup](cleanup.md)'s job.
