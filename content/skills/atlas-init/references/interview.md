# Interview — fill the atlas by asking

Four passes in a fixed order: vision, vocabulary, tools, context. Vision settles what the rest serves, and vocabulary settles the terms the later passes reuse. Nothing is written until the user confirms it.

## 1. Scaffold

No atlas yet → follow **Scaffold** in [SKILL.md](../SKILL.md), then ask the one question in [ask about tracking](ask-about-tracking.md).

Atlas exists → keep everything in it and ask only about what's missing. A candidate whose slug is taken is already covered; drop it.

## 2. Read the evidence

Two inputs feed every pass: the original prompt and the code. Read the files listed under **Read the evidence** in [vision](vision.md) once, and don't re-read them per pass.

The evidence decides what to ask. It never becomes an entry by itself, and neither the prompt nor a project plan gets written into the atlas. A new repo with only a prompt is a normal case, and so is existing code with no prompt; neither is a reason to skip a pass.

**Done when** every file in that set that exists has been read.

## 3. Pass 0 — vision

Follow [vision](vision.md). If `vision.md` exists but lacks some dimensions, use its rerun steps for those dimensions only. If it is complete, skip this pass.

**Done when** every dimension is approved or skipped with a stated reason, and `vision.md` holds the approved ones.

## 4. Pass 1 — vocabulary

From the prompt and the code, list the terms that are named two ways, used with a narrower meaning than usual, specific to this domain, or likely to be misread. A project-specific `schema` needs defining before an agent assumes JSON Schema.

Take one term at a time through [vocabulary](vocabulary.md), including its challenge to an ambiguous or misleading name. If nothing looks unclear, ask which concepts need a shared meaning rather than assuming there are none.

**Done when** every listed term has been confirmed, edited, or dropped.

## 5. Pass 2 — tools

List candidate domains from the prompt and from what the code uses. Take one domain at a time through [tools](tools.md), which says which domains are strategic and what to ask when the atlas and the source disagree.

Always ask about these three, using their schemas in [the entry format](entry-format.md):

- `issue-tracker`: infer it from the configured MCP servers and the tracker CLIs present. Propose `approved`, `project`, `keyFormat`, and `access`. With no tracker, propose `approved: none` and `access: []`.
- `branch-naming`: infer it from `git branch -r` and `git log --merges --oneline -50`. When no pattern shows, propose the schema's defaults. The body gives good and bad examples from the repo's own branches.
- `branch-policy`: infer it from `git branch -r`, `git log --merges --oneline -50`, the bases of recent PRs (`gh pr list --state merged --limit 50 --json baseRefName,headRefName`), and the merge methods the host allows (`gh api repos/{owner}/{repo} --jq '{default_branch,allow_merge_commit,allow_squash_merge,allow_rebase_merge}'`). Propose `prBase`, `branches`, and, where past PRs show releases, `release`. If the host allows several methods and the history doesn't settle it, ask which one to record.

**Done when** every candidate domain, and all three of these, has been confirmed, edited, or dropped.

## 6. Pass 3 — context

Ordinary product scope, architecture, and stack choices are not `decision` entries, because the code already shows them. Look for what is unusual and specific to this repo: an exceptional constraint, a strange bug, a known pitfall, a mistake agents keep making, or an external system whose purpose isn't obvious.

Present the candidates as a numbered list, each with its slug, title, `kind`, drafted body, and a `tension:` line if it diverges from the vision. Ask the user to keep, edit, or drop each. Write the confirmed ones per [context](context.md). Give a candidate a `relatedTerms` slug only when that vocabulary file exists.

Zero context entries is a normal result for a young codebase.

**Done when** every candidate has been confirmed, edited, or dropped, and the confirmed ones are files.

## 7. Report

State what was scaffolded, what was proposed, and what was written. Tracked atlas → invoke `/commit`. Untracked → there is nothing to commit. Close by naming `/atlas-recall` for reading, and `/atlas-init` for every later change.

**Done when** all four passes ran or were skipped for a stated reason, and every confirmed candidate is a file.
