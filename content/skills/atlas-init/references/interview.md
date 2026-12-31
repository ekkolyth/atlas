# Interview — fill the atlas by asking

Four passes in a fixed order: vision, vocabulary, tools, context. Vision settles what the rest serves, and vocabulary settles the terms the later passes reuse. Nothing is written until the user confirms it.

Each pass drafts what the evidence states and shows the drafts in one message. It asks a question only for what the evidence can't state.

## 1. Scaffold

No atlas yet → follow **Scaffold** in [SKILL.md](../SKILL.md).

Atlas exists → keep everything in it and ask only about what's missing. A new candidate whose slug is taken is already covered; skip it and leave the file alone. The entries an earlier scan wrote are the exception, as below.

When [the scan](scan.md) ran earlier in this conversation, nobody has confirmed what it wrote. Its report sets what the passes open with:

- each entry it wrote goes first in its pass's list, for the same keep, edit, or drop
- each `vision.md` section it wrote goes through step 2 of [vision](vision.md), where the user approves or corrects it
- each conflict is a question in the pass it belongs to
- each entry it reported as diverging from `vision.md` gets a drafted `tension:` line to confirm
- its gaps are candidates: the vision dimensions nothing stated, and a missing `issue-tracker`, `branch-naming`, or `branch-policy`

## 2. Read the evidence

Two inputs feed every pass: the original prompt and the repo. Find and read the sources as steps 2 and 3 of [the scan](scan.md) do: the docs, the tool evidence, and the tracker and branch evidence. Read them once, and don't re-read them per pass. When the scan ran earlier in this conversation, reuse what it read.

The evidence supplies the drafts and decides what to ask. Neither the prompt nor a project plan gets written into the atlas unconfirmed. A new repo with only a prompt is a normal case, and so is existing code with no prompt; neither is a reason to skip a pass.

**Done when** every source on the scan's list has been read or falls under one of its exclusions.

## 3. Review a list of drafts

The vocabulary, tools, and context passes each show their candidates as one numbered list in one message. The vision pass has its own steps.

- **Draft every field.** Each candidate shows its slug and every field its schema in [the entry format](entry-format.md) takes, filled from the evidence. [Vocabulary](vocabulary.md), [tools](tools.md), and [context](context.md) say what earns an entry, how to draft each field, and what to check against the existing entries and the vision. Follow them, and show the drafts in the list instead of one entry at a time.
- **Mark what the evidence doesn't give.** Leave that field out of the draft and name it under the candidate, so the user can supply it in the same reply. A field the user doesn't supply stays out of the entry.
- **Ask once per list.** The user replies keep, edit, or drop for each number, and can add a candidate the list lacks. Show an edited draft again until the user keeps or drops it; a kept draft is settled.
- **Write each kept candidate** after the reply. Write an edited one only after the user keeps its re-shown draft.
- **Delete a dropped candidate's file** when the scan wrote one, so a rejected entry is never committed or recalled.

A candidate the evidence can't draft at all, or one where two sources disagree, comes after the list as its own question, one per message.

A candidate the user adds, and one settled by an answer to those questions, is drafted the same way and shown. Write it only after the user keeps it.

**Done when** every candidate, including the ones the user added or an answer settled, is kept or dropped, each kept one is a file, no dropped one has a file, and every question after the list is answered.

## 4. Pass 0 — vision

Follow [vision](vision.md). If `vision.md` exists but lacks some dimensions, use its rerun steps for those dimensions only. If every dimension has a section and the scan wrote none of them in this conversation, skip this pass.

**Done when** every dimension is approved or skipped with a stated reason, and `vision.md` holds each one.

## 5. Pass 1 — vocabulary

From the prompt and the code, list the terms that are named two ways, used with a narrower meaning than usual, specific to this domain, or likely to be misread. A project-specific `schema` needs defining before an agent assumes JSON Schema.

Draft each term per [vocabulary](vocabulary.md). When a name is ambiguous, misleading, or non-idiomatic, draft the clearer name as `canonical` and state the concern under the candidate. If nothing looks unclear, ask which concepts need a shared meaning rather than assuming there are none.

**Done when** every listed term has been kept or dropped, and the kept ones are files.

## 6. Pass 2 — tools

List candidate domains from the prompt and from what the code uses. [Tools](tools.md) says which domains are strategic. Draft a domain when the manifests and imports show one tool for it. A domain with no tool in the source, with two or more, or with a tool that differs from its atlas entry is a question after the list, worded per the table in [tools](tools.md).

`alternatives` and `reason` are rarely in the evidence. Name them under each candidate as missing, per step 3, so the user can say in the same reply which picks replaced something that was tried or considered, and why it lost.

Always include these three, using their schemas in [the entry format](entry-format.md):

- `issue-tracker`: infer it from the configured MCP servers and the tracker CLIs present. Draft `approved`, `project`, `keyFormat`, and `access`. With no tracker, draft `approved: none` and `access: []`.
- `branch-naming`: infer it from `git branch -r` and `git log --merges --oneline -50`. When no pattern shows, draft the schema's defaults. The body gives good and bad examples from the repo's own branches.
- `branch-policy`: infer it from the evidence listed under its schema. Draft `prBase`, `branches`, and, where past PRs show releases, `release`. If the host allows several methods and the history doesn't settle it, ask which one to record.

**Done when** every candidate domain, and all three of these, has been kept or dropped, and the kept ones are files.

## 7. Pass 3 — context

Ordinary product scope, architecture, and stack choices are not `decision` entries, because the code already shows them. Look for what is unusual and specific to this repo: an exceptional constraint, a strange bug, a known pitfall, a mistake agents keep making, or an external system whose purpose isn't obvious.

Draft each candidate per [context](context.md), with its `kind`, its `trigger`, and a `tension:` line if it diverges from the vision. Give a candidate a `relatedTerms` slug only when that vocabulary file exists.

The evidence rarely shows these, so the list's one ask names what the user can add in the same reply: anything else that has surprised people or keeps going wrong. Zero context entries is a normal result for a young codebase.

**Done when** every candidate has been kept or dropped, and the kept ones are files.

## 8. Report

State what was scaffolded, what was proposed, and what was written. Then run `git -C "$REPO_ROOT" check-ignore -q .atlas/README.md`:

- Exit 1, git sees the atlas → invoke `/commit`.
- Exit 0, git ignores it → ask the one question in [ask about tracking](ask-about-tracking.md). On yes, follow its steps until the check exits 1, then invoke `/commit`. If it still exits 0 after the user's change, say which line `git check-ignore -v .atlas/README.md` names, say that nothing was committed, and stop there. On no, there is nothing to commit.

Before invoking `/commit`, run the credentials check from **Scaffold** in [SKILL.md](../SKILL.md) and wait until it passes.

Close by naming `/atlas-recall` for reading, and `/atlas-init` for every later change.

**Done when** all four passes ran or were skipped for a stated reason, every kept candidate is a file, and the atlas is committed, the user declined tracking, or the user has been told which ignore line still blocks it.
