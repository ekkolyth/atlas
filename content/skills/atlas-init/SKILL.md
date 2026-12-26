---
name: atlas-init
description: "[atlas] use when a repo has no atlas and needs one scaffolded and seeded, or another skill has an entry with nowhere to go"
---

Scaffolds this project's atlas — `context/`, `vocabulary/`, `tools/`, `credentials/`, a `README.md` — then runs four ordered passes and proposes entries for confirmation before writing anything.

Structure and seed happen in the same run. Discovery is grounded in two sources of evidence: the **original prompt** and the **existing code**. Vision comes first — the `/atlas-vision` interview settles what the whole atlas serves before anything gets filed into it. Then vocabulary, because everything downstream reuses the terms it settles; then the strategic tool choices that would be expensive to reverse; then whatever narrow context is genuinely non-idiomatic. Nothing is inferred and nothing is written unconfirmed.

Normally run once per repo; a repo that already has an atlas reaches for `/atlas-update`, `/atlas-modeling`, `/atlas-tools`, or `/atlas-recall` for ongoing edits instead of re-running this.

Every entry this skill seeds follows [the entry format](references/entry-format.md) — the frontmatter schema per surface, the `kind` taxonomy, and the tracking opt-in. Read it before writing the first entry.

## Pre-checks

- Inside a git repository — `git rev-parse --show-toplevel` must succeed. Every path below is resolved from that root, never from the current working directory.
- The atlas is `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`; call it `$ATLAS`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`".
- Nothing already scaffolded at the resolved location, unless explicitly resuming — see **Existing atlas** below for what that means and the one escape hatch.

## Existing atlas — abort or resume

`$ATLAS/README.md` already present (from the check above) is the signal init already ran here.

- **Default: stop.** Say so, and point at `/atlas-update`, `/atlas-modeling`, `/atlas-tools`, `/atlas-recall` for ongoing edits.
- **Resume — only when the user explicitly asks for it** (rerun, reseed, resume): directories and `README.md` are already correct, so skip straight to the seeding pass (below) against the existing `$ATLAS`. Never rewrite `README.md` on a resume. `$ATLAS/vision.md` missing → offer pass 0 first; present → skip it (revising an existing vision is `/atlas-vision`'s rerun flow, not a resume concern). If a proposed slug collides with a file that already exists, treat that as "already covered" — drop the candidate, don't overwrite it.

## Steps

Fresh run only — the sequence below assumes **Existing atlas** found nothing.

### 1. Scaffold directories

```bash
mkdir -p "$ATLAS/context" "$ATLAS/vocabulary" "$ATLAS/tools" "$ATLAS/credentials"
chmod 700 "$ATLAS/credentials"
if [ ! -f "$ATLAS/credentials/creds.json" ]; then
    echo '{}' > "$ATLAS/credentials/creds.json"
    chmod 600 "$ATLAS/credentials/creds.json"
fi
```

No kind folders under `context/` here — those get created one at a time, by the write that first needs one, so a fresh atlas doesn't ship four empty directories.

Empty is fine — nothing downstream treats an empty surface as an error. `credentials/` isn't an entry surface — it's a single JSON file for local test/build credentials, scaffolded empty and never overwritten. Never write a value into it here or at any later step; the user fills it in themselves.

### 2. Copy the README

[README-TEMPLATE.md](README-TEMPLATE.md) ships as a sibling of this file — same directory, placed there by the build the same way `SKILL.md` itself is — so it resolves relative to wherever this file is actually being read from, not a hardcoded absolute path. Copy it byte-for-byte to `$ATLAS/README.md`. No placeholder substitution: the template already carries no project name and no summary, nothing that needs filling in. It's meant to be hand-edited later if a project's practice diverges from what it says — write it once here and never touch it again.

### 3. Ask about tracking

"Git-track this atlas? (yes/no, default no)." To answer a yes — the `.gitignore` carve-out to print and how to verify it: [references/ask-about-tracking.md](references/ask-about-tracking.md).

### 4. Discover and seed

See **Discovery** below. Four ordered passes — vision, then vocabulary, then strategic tools, then context. The order matters: the vision settles what the downstream passes serve, and terms get settled before anything else reuses them.

### 5. Report

State what got scaffolded, and what got proposed vs. what actually got written. Tracked → invoke `/commit`; if the carve-out isn't added yet it'll correctly find nothing to stage, which is expected until the user adds it. Untracked (default) → skip the commit, there's nothing git can see yet. Close by naming `/atlas-vision`, `/atlas-update`, `/atlas-modeling`, `/atlas-tools`, `/atlas-recall`, and `/atlas-cleanup` as where ongoing work goes next.

## Dirty init — scaffolding mid-conversation

When a *writing* skill (`/atlas-update`, `/atlas-modeling`, `/atlas-tools`) has an entry to record and finds no atlas: [references/dirty-init.md](references/dirty-init.md).

## Discovery

Two inputs feed every pass: **the original prompt** and **the code**.

The prompt is *evidence*, not content. It tells you which terms are load-bearing and which tool domains this project will actually lean on. It never gets written into the atlas — the atlas is not a project-planning surface, and a prompt transcribed into a `context` entry is noise.

Where a codebase already exists, read it before asking anything. A bounded set of files, not a repo crawl:

- The root manifest for whatever ecosystem this is (`package.json`, `go.mod`, `Cargo.toml`, `pyproject.toml` — whichever exists).
- The root `README`.
- For a monorepo, the top-level workspace directory names — a listing, not a deep read of each one.
- One or two more files that plainly summarize the system, if they exist — a top-level architecture doc, a decisions/ADR index, a `docker-compose.yml`. Stop there.

Deliberately skip `.claude/rules/**` and any `CLAUDE.md` / `AGENTS.md` rule digest. Whatever's already written down as a rule doesn't need a second home here.

A greenfield repo with a detailed prompt is a normal case — the prompt alone is enough to run all four passes. An empty prompt with an existing codebase is equally normal. Neither is a reason to skip a pass.

### Pass 0 — Vision

Invoke the `/atlas-vision` interview — that skill owns the dimensions, the
lock-and-echo mechanics, and the write of `$ATLAS/vision.md`; this pass is an
invocation, not a reimplementation. It runs first because it settles what the
other three passes serve: vocabulary challenges, the "would picking differently
hurt?" call in the tools pass, and the narrowness bar for context all get judged
against what the vision says the project is optimizing for.

The evidence read is shared — `/atlas-vision` reads the same bounded file set
listed above, so don't re-read it per pass.

### Pass 1 — Vocabulary

Ubiquitous language between the user and every future agent. This runs before tools and context because everything downstream reuses the terms it settles.

From the prompt and the code, surface terms that are **inconsistent** (the same concept named two ways), **overloaded** (a general technical word used with a narrower project meaning), **domain-specific**, or otherwise **likely to be misread**.

Ask **one term at a time**: what it means here, what to call it, what names to avoid.

**Challenge a term that's ambiguous, misleading, or non-idiomatic.** Name the concern and propose a clearer canonical alternative — don't transcribe the first label offered. A term that survives a challenge is worth more than one that was never questioned.

- A project-specific `schema` needs defining before an agent assumes JSON Schema.
- An agent that manages review agents should prompt consideration of *review orchestrator* rather than silently recording the weaker *review coordinator*.

Write only what the user confirms, including a renamed or revised term after a challenge. If nothing looks fuzzy, ask which concepts need a shared meaning rather than assuming there are none.

### Pass 2 — Strategic tools

Derive candidate domains from the prompt and from actual usage in the code.

Ask only about choices that **establish a pervasive implementation pattern**, or that would **cost a major rewrite** to change later — UI primitives, forms, validation, authentication, routing, persistence, and their kin. One domain at a time; write only after confirmation.

Domains are not limited to importable libraries — the env-var source of truth, the package manager, and the task runner each own one. But do not inventory dependencies: a logger, a date helper, a lint plugin own no domain and don't belong here. If the answer to "would picking differently later hurt?" is "not really", it isn't strategic.

Three domains are always asked, whatever that filter says: `issue-tracker`, `branch-naming`, and `branch-policy`. Every atlas has all three, because agents in the harness and the `ticket`, `pr`, and `pr-merge` skills read them.

- `issue-tracker`: infer it from the configured MCP servers and the tracker CLIs present. Propose `approved`, `project`, `keyFormat`, and `access`. With no tracker, propose `approved: none` and `access: []`.
- `branch-naming`: infer it from `git branch -r` and `git log --merges --oneline -50`. When no pattern shows, propose the defaults in the `branch-naming` schema in `references/entry-format.md`. The body gives good and bad examples taken from the repo's own branches.
- `branch-policy`: infer it from `git branch -r`, `git log --merges --oneline -50`, the bases of recent PRs (`gh pr list --state merged --limit 50 --json baseRefName,headRefName`), and the merge methods the host allows (`gh api repos/{owner}/{repo} --jq '{default_branch,allow_merge_commit,allow_squash_merge,allow_rebase_merge}'`). Propose `prBase`, `branches`, and, where past PRs show releases, `release`. Several allowed methods and no clear history → ask which one to record.

Confirm all three one at a time like every other Pass 2 domain, and write them in the schemas in `references/entry-format.md`.

**Reconcile dissent.** For each strategic domain, compare what the atlas documents against the manifests and the real imports:

| atlas | Source | Do |
|---|---|---|
| nothing | nothing | ask for the approved choice |
| nothing | one tool | ask whether it's approved |
| a tool | same tool | agree — don't re-ask |
| anything | two or more, or a mismatch | ask: migration drift, or intentional coexistence? |

The resulting entry either names the approved tool and says what the rejected alternatives were, or defines the explicit boundary that justifies coexistence. Two form libraries in one repo triggers reconciliation — never a silent pick.

### Pass 3 — Context, narrowly

Ordinary product scope, architecture, and stack selection are **not** `decision` entries. That's what the code and the plan already say.

Reserve context for what's genuinely non-idiomatic and repo-specific: an exceptional constraint, an unusual implementation choice, a strange bug, a discovered pitfall, a recurring agent error that keeps needing reconciliation. A named external system whose purpose isn't obvious gets a `reference`, with its `url`.

Cap it small. Zero context entries is a legitimate outcome for a young codebase — don't invent one to have something to show.

### Confirming every pass

Present candidates before writing anything — slug, one-line title or term, `kind` (context only), and the drafted body — numbered so the user can refer to one by number, and ask them to keep, edit, or drop each. Nothing is written until confirmed. A confirmed context candidate lands at `context/<kind>/<slug>.md`; create the kind folder on first use and leave the rest uncreated. Two candidates in the same run must not share a slug even when their kinds differ — `context/` slugs are unique surface-wide. Only give a context candidate a `relatedTerms` entry when the vocabulary file it names is being written in the same run, or already exists — a slug that resolves to no file is a dangling reference.

Write survivors using these shapes, exactly, no extra fields, no history field on either:

```yaml
---
title: Short human title
kind: decision | pitfall | constraint | reference
trigger: when designing a form     # optional — atlas-recall greps this
appliesTo:                          # optional — file globs
  - "apps/web/**/*.tsx"
relatedTerms:                       # optional — slugs in vocabulary/
  - budget-entry
url: https://internal.docs/x        # optional — where the thing actually lives
tension: violates X — because Y     # optional — divergence from vision.md
---

# {title}

Prose body.
```

A context candidate that diverges from what pass 0's `vision.md` says gets a
proposed `tension:` one-liner alongside its draft — confirmed, edited, or
dropped like any other field. Divergence never drops the candidate itself; an
entry at odds with the vision is exactly what a future reader needs surfaced.

```yaml
---
term: budget entry
canonical: subscription entry
avoid: [bill, subscription, expense]
appliesTo:
  - "apps/web/**"
  - "packages/core/**"
---

Definition. When to use, when not to.
```

```yaml
---
domain: forms
approved: "@tanstack/react-form"
alternatives: [react-hook-form]
reason: brief why-not
---

Usage notes, or the boundary that justifies coexistence.
```

`title` + `kind` (context), `term` + `canonical` (vocabulary), and `domain` + `approved` (tools; `branch-policy` has its own schema) are the only required fields — omit anything the pass didn't produce or the user didn't confirm.

## Forbidden patterns

- Scaffolding or seeding over an atlas that already has a `README.md`, without the user explicitly asking to resume.
- Template-substituting `README-TEMPLATE.md` instead of copying it verbatim.
- Editing `.gitignore` directly instead of printing the carve-out for the user to add.
- Overwriting an existing `credentials/creds.json`, or writing a credential value into it on the user's behalf.
- Writing a candidate entry the user hasn't confirmed, or overwriting a file an entry's slug collides with — including a collision in a different kind folder, which is still a collision.
- Writing a context entry flat at `context/<slug>.md`, or scaffolding kind folders nothing has been filed into.
- Seeding a fact that's already written down as a rule, the tech stack itself, anything a five-minute skim would reveal, or in-progress work.
- Writing the prompt, a project plan, or ordinary product scope into the atlas — the prompt is evidence for what to ask, never content to store.
- Recording a `decision` for an ordinary architecture or stack choice. That surface is for the non-idiomatic and repo-specific.
- Transcribing the first term the user offers without challenging one that's ambiguous, misleading, or non-idiomatic.
- Asking about more than one term or one tool domain at a time.
- Inventorying dependencies — a `tools/` entry is for a choice that sets a pervasive pattern or would be expensive to reverse, not for every package.
- Picking silently when the atlas and the source disagree, or when two tools serve one domain. That's a reconciliation question for the user.
- Inferring or auto-writing any vocabulary or tool entry.
- Adding a history field to any entry, on any surface — there isn't one, ever.
