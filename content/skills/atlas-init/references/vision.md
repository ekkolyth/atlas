# Vision — `vision.md`

Interviews for and writes `$ATLAS/vision.md` — the single prose document that
records why this repo exists, what it optimizes for, where authority sits, and
what success means. The vision is the anchor the rest of the atlas serves:
context, vocabulary, and tools entries are recorded in service of it, and an
entry that diverges from it carries a `tension:` line naming the divergence
rather than being rejected. Without a vision, every session re-derives the
project's intent — or guesses.

The interview is the product. Vision is not derivable from code — code shows
what's built, never what it's *for* — so nothing here is inferred and written
unconfirmed. The interview drafts the dimensions the evidence states, asks about
the rest, and writes only what the user approved.

The steps and forbidden patterns below are for the interview. [The scan](scan.md) uses only the list of dimensions and the file format, and writes what a doc already states.

## What `vision.md` is — and is not

- **One prose doc at the atlas root.** No frontmatter, no entry taxonomy, no
  slug. It is not an entry surface and follows none of the entry format.
- **The recall preamble source.** `/atlas-recall` leads every digest with a
  compressed summary of it, but never returns it as a search match.
- **Cleanup-exempt.** `/atlas-init cleanup` never flags, prunes, or edits it — though
  it does flag *other* entries whose `tension:` line references a vision that no
  longer says that.
- **Written only here.** [The interview](interview.md) runs this file as its
  pass 0, and [the scan](scan.md) writes only what a doc already states.

## Steps

`$ATLAS/vision.md` already present → this is a **rerun**; skip to Rerun below.

### 1. Read the evidence

Bounded, not a repo crawl. [The interview](interview.md) reads the scan's wider set instead, once for all its passes:

- The root manifest for whatever ecosystem this is (`package.json`, `go.mod`,
  `Cargo.toml`, `pyproject.toml` — whichever exists).
- The root `README`.
- For a monorepo, the top-level workspace directory names — a listing, not a
  deep read of each one.
- One or two more files that plainly summarize the system, if they exist,
  such as an architecture doc or an ADR index. Stop there.

The original prompt is evidence too — a greenfield repo with a detailed prompt
is a normal case, and the prompt alone is enough to interview from. Evidence
supplies the drafts in step 2 and shapes *which questions to ask and how to
phrase them* in step 3; it never becomes an answer the user didn't confirm. A
README that states a goal is a candidate to confirm, not a fact to transcribe.

The dimensions are fixed. The checklist below is the coverage guarantee:

| Dimension | What it settles | In the interview |
|---|---|---|
| Purpose + roles | the outcomes this project exists to produce, and the distinct roles it plays in producing them | drafted |
| Users | who encounters this, and in what capacity | drafted |
| Scope + direction | what's deliberately in, what's explicitly out, which ideas are parked on purpose, and where this grows once the core earns trust | drafted |
| Why this exists | why this and not an alternative — the differentiator or forcing constraint | asked |
| Operating philosophy + authority | how the project behaves when its goals conflict — what gets sacrificed for what — and what the system may decide on its own vs. what stays with a human or another system | asked |
| Success criteria | what observably true means "this is working", and which criterion gates the rest | asked |

A `vision.md` written before these six may have sections named "Scope +
non-goals", "Long-term direction", "Operating philosophy", or "Role +
authority". Each counts as covering the dimension that now includes it, and
keeps its heading until the user revisits it.

### 2. Draft the stated dimensions

Write the three drafted dimensions as sections from what the evidence states,
and show all three in one message. The user approves or corrects each. Show a
corrected section again; an approved one is settled, and is shown again only
when step 3 adds to it. Write each section to `vision.md` when it is approved,
per step 5.

A drafted dimension the evidence says nothing about moves to step 3 as a
question. So does the part of one the evidence leaves out. Scope + direction is
the usual case: docs state what is in, and rarely what was left out on purpose
or where the project grows next.

**Done when** each of the three is approved or has moved to step 3, and every part the evidence left out has moved to step 3.

### 3. Ask the rest

The asked dimensions are the ones docs and code rarely state, so each gets a
question even when the evidence hints at an answer; the hint becomes the
recommended option. The phrasing of each question comes from the evidence, so a
personal site never gets asked about "authority models" verbatim — it gets the
dimension translated into its own terms, or the dimension skipped outright when
it genuinely doesn't apply.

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
  question the repo makes meaningless. Save the skip per step 5.

### 4. Synthesize

Write one section for each dimension that took a question in step 3, scaled to
its complexity, and show them together in one message. For a drafted dimension
that step 2 already wrote, show its section again with the answers merged in;
the approved text replaces the written section. The user approves or
corrects each. A section the user corrects gets re-presented, not silently
amended. Composite positions are normal: when the interview surfaced several
complementary roles, the synthesis unifies them rather than forcing a pick
between parts of the same vision. Write each section to `vision.md` when it is
approved, per step 5.

### 5. Write `vision.md`

Write a section as soon as the user approves it, and never before, so an
interview that stops early keeps what was approved. Plain markdown at
`$ATLAS/vision.md`: a `# Vision` title, then one `##` section per approved
dimension in the table's order, prose bodies, no frontmatter. The approved
section text is the file — synthesis happened in steps 2 and 4, so writing is
transcription, not another edit pass.

A skipped dimension gets its heading and one line, `Skipped: <reason>`, written
only after the user agrees to the skip. List the skips with the sections shown in
step 4, so one reply settles both. A later run reads that line as settled.

### 6. Report

State the path and which dimensions were captured vs. skipped. If the atlas is
git-tracked (the default; see
[the entry format](entry-format.md)), name `/commit` as the next
step. Untracked (`.atlas/` in `.gitignore`) → nothing to commit. Close by noting that
`/atlas-recall` now leads every digest with this vision, and that entries
diverging from it should carry a `tension:` line.

## Rerun — revisiting an existing vision

`$ATLAS/vision.md` present → never re-interview from scratch and never
overwrite wholesale.

1. Read the current doc. Show its section list, and name the dimensions that
   have no section: an interview that stopped early leaves those. A `Skipped:`
   section is settled, not missing; revisit it only when the user names it.
2. `[dimension]` argument given → revisit that dimension. Otherwise ask which
   dimensions the user wants revisited or finished — direction shifts rarely
   touch all of them. A dimension with no section runs through steps 2 to 5
   above, not the diff below.
3. Interview only those dimensions, with the current section text as the
   starting position to challenge rather than a blank slate.
4. Present every changed section **as a diff against the current text** — what
   it said, what it would say — and get approval per section.
5. Rewrite the file with approved changes; untouched sections carry over
   byte-for-byte.
6. Recommend `/atlas-init cleanup` afterwards — a vision change can strand `tension:`
   lines on entries that referenced what it used to say.

## Forbidden patterns

- Writing any section the user hasn't approved, or drafting an asked
  dimension from code instead of asking — code can't answer "why".
- Re-asking a locked answer, or re-presenting settled positions as a fresh menu
  of options.
- Silently reconciling a contradiction instead of surfacing it as one targeted
  confirm.
- Bundling multiple questions into one message.
- Overwriting an existing `vision.md` without the diff-based rerun flow.
- Frontmatter, a `kind`, a slug, or any entry-format field on `vision.md` — it
  is not an entry.
- Seeding or editing `context/`, `vocabulary/`, or `tools/` from here — this
  path writes exactly one file.
- Rejecting or watering down an atlas entry because it diverges from the
  vision. Divergence is `tension:` material on the entry, never a veto — that
  check lives in the entry references, not here, but nothing here may
  instruct otherwise.
- Transcribing a README's or prompt's stated goal as a locked answer without
  confirming it.
