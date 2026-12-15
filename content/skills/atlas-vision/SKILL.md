---
name: atlas-vision
description: "[atlas] use when a repo's vision doc needs capturing or revisiting, or atlas-init runs its vision pass"
argument-hint: "[dimension] — revisit only this dimension of an existing vision"
---

Interviews for and writes `$ATLAS/vision.md` — the single prose document that
records why this repo exists, what it optimizes for, where authority sits, and
what success means. The vision is the anchor the rest of the atlas serves:
context, vocabulary, and tools entries are recorded in service of it, and an
entry that diverges from it carries a `tension:` line naming the divergence
rather than being rejected. Without a vision, every session re-derives the
project's intent — or guesses.

The interview is the product. Vision is not derivable from code — code shows
what's built, never what it's *for* — so nothing here is inferred and written
unconfirmed. The skill asks, locks each answer, and synthesizes only what the
user approved.

## What `vision.md` is — and is not

- **One prose doc at the atlas root.** No frontmatter, no entry taxonomy, no
  slug. It is not an entry surface and follows none of the entry format.
- **The recall preamble source.** `/atlas-recall` leads every digest with a
  compressed summary of it, but never returns it as a search match.
- **Cleanup-exempt.** `/atlas-cleanup` never flags, prunes, or edits it — though
  it does flag *other* entries whose `tension:` line references a vision that no
  longer says that.
- **Written only here.** `atlas-init` invokes this skill as its pass 0; no other
  skill writes it.

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.
- An atlas at the resolved location (`$ATLAS/README.md` present). Missing →
  **offer a dirty init** rather than stopping: ask once whether to scaffold one,
  and on yes run the structure-only procedure in `atlas-init`'s **Dirty init —
  scaffolding mid-conversation** section, then carry straight on with the
  interview. On no, drop the write, finish the rest of the task, and don't ask
  again this session.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`.

`$ATLAS/vision.md` already present → this is a **rerun**; see Rerun below.

### 2. Read the evidence

Bounded — the same set `atlas-init`'s discovery reads, not a repo crawl:

- The root manifest for whatever ecosystem this is (`package.json`, `go.mod`,
  `Cargo.toml`, `pyproject.toml` — whichever exists).
- The root `README`.
- For a monorepo, the top-level workspace directory names — a listing, not a
  deep read of each one.
- One or two more files that plainly summarize the system, if they exist. Stop
  there.

The original prompt is evidence too — a greenfield repo with a detailed prompt
is a normal case, and the prompt alone is enough to interview from. Evidence
shapes *which questions to ask and how to phrase them*; it never becomes
answers. A README that states a goal is a candidate to confirm, not a fact to
transcribe.

### 3. Interview

Fixed dimensions, adaptive questions. The checklist below is the coverage
guarantee; the phrasing of each question comes from the evidence, so a personal
site never gets asked about "authority models" verbatim — it gets the dimension
translated into its own terms, or the dimension skipped outright when it
genuinely doesn't apply.

| Dimension | What it settles |
|---|---|
| Purpose + roles | the outcomes this project exists to produce, and the distinct roles it plays in producing them |
| Operating philosophy | how the project behaves when its goals conflict — what gets sacrificed for what |
| Role + authority | what the system may decide on its own vs. what stays with a human or another system |
| Users | who encounters this, and in what capacity |
| Scope + non-goals | what's deliberately in, and what's explicitly out — including future-state ideas parked on purpose |
| Success criteria | what observably true means "this is working", and which criterion gates the rest |
| Why this exists | why this and not an alternative — the differentiator or forcing constraint |
| Long-term direction | where this grows once the core earns trust |

Mechanics, all mandatory:

- **One question per message.** A topic needing more exploration becomes
  multiple questions, never a bundle. Ask through the harness question prompt
  where there is one, per `list-nesting.md`.
- **Multiple choice preferred**, with a stated recommendation and the reasoning
  for it. Open-ended is fine where choices would be forced.
- **Lock and echo.** Every answer gets restated as "Locked: …" at the top of the
  next message before the next question. A locked answer is settled — never
  re-asked, never re-presented as a menu. When one live option remains, say
  "locking X per your earlier answer" rather than dressing it up as a choice.
- **Contradiction check.** A new answer that conflicts with an earlier lock gets
  surfaced immediately, as one targeted confirm ("earlier we locked X — does
  this change it?"), never silently reconciled in either direction.
- **Skip what doesn't apply**, and say so in one line rather than asking a
  question the repo makes meaningless.

### 4. Synthesize

Present the vision as sections — one per dimension that produced content —
scaled to their complexity, and get approval after each section before moving
to the next. A section the user corrects gets re-presented, not silently
amended. Composite positions are normal: when the interview surfaced several
complementary roles, the synthesis unifies them rather than forcing a pick
between parts of the same vision.

### 5. Write `vision.md`

Only after every section is approved. Plain markdown at `$ATLAS/vision.md`: a
`# Vision` title, then one `##` section per approved dimension, prose bodies,
no frontmatter. The approved section text is the file — synthesis happened in
step 4, so writing is transcription, not another edit pass.

### 6. Report

State the path and which dimensions were captured vs. skipped. If the atlas is
git-tracked (the `.gitignore` carve-out from
[the entry format](../atlas-init/references/entry-format.md) is in place — it
must include the `!.agents/atlas/vision.md` line), name `/commit` as the next
step. Untracked (the default) → nothing to commit. Close by noting that
`/atlas-recall` now leads every digest with this vision, and that entries
diverging from it should carry a `tension:` line.

## Rerun — revisiting an existing vision

`$ATLAS/vision.md` present → never re-interview from scratch and never
overwrite wholesale.

1. Read the current doc. Show its section list.
2. `[dimension]` argument given → revisit that dimension. Otherwise ask which
   dimensions the user wants revisited — direction shifts rarely touch all of
   them.
3. Interview only those dimensions, with the current section text as the
   starting position to challenge rather than a blank slate.
4. Present every changed section **as a diff against the current text** — what
   it said, what it would say — and get approval per section.
5. Rewrite the file with approved changes; untouched sections carry over
   byte-for-byte.
6. Recommend `/atlas-cleanup` afterwards — a vision change can strand `tension:`
   lines on entries that referenced what it used to say.

## Forbidden patterns

- Writing any section the user hasn't approved, or auto-generating the vision
  from code alone — the interview is the only source, and code can't answer
  "why".
- Re-asking a locked answer, or re-presenting settled positions as a fresh menu
  of options.
- Silently reconciling a contradiction instead of surfacing it as one targeted
  confirm.
- Bundling multiple questions into one message.
- Overwriting an existing `vision.md` without the diff-based rerun flow.
- Frontmatter, a `kind`, a slug, or any entry-format field on `vision.md` — it
  is not an entry.
- Seeding or editing `context/`, `vocabulary/`, or `tools/` from here — this
  skill writes exactly one file.
- Rejecting or watering down an atlas entry because it diverges from the
  vision. Divergence is `tension:` material on the entry, never a veto — that
  check lives in the writing skills, not here, but this skill must never
  instruct otherwise.
- Transcribing a README's or prompt's stated goal as a locked answer without
  confirming it.
