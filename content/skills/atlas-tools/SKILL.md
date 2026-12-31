---
name: atlas-tools
description: "[atlas] use when a domain needs its approved tool looked up or recorded — validation, orm, forms, env, package manager, CI"
argument-hint: "<domain> — the tool domain to look up or register, e.g. validation, orm, forms, http-client"
---

Reads or writes one `tools/<domain-slug>.md` entry — the atlas surface recording exactly one approved tool per domain — library, CLI, or workflow tool alike, plus what else was considered and why it lost. A registered domain is a pure lookup: read the file, hand back the approved pick, and don't relitigate a decision that's already made. An unregistered domain flips into a short interview — what's approved, what else was considered, why the alternatives lost — and the answer gets written down so the next lookup for the same domain is instant. This is the direct, single-domain hit; `atlas-recall` is the fuzzy cross-surface search for when the domain key itself isn't known yet. Every write overwrites the target file in place; there's no separate history field to maintain by hand, because git already carries whatever came before once the atlas opts into tracking.

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.
- An atlas at the resolved location (`$ATLAS/README.md` present). Missing → **offer a dirty init** rather than stopping: ask once whether to scaffold one, and on yes run the structure-only procedure in `atlas-init`'s **Dirty init — scaffolding mid-conversation** section, then carry straight on with the write below. On no, drop the atlas write, finish the rest of the task, and don't ask again this session. Never send the user away to run `/atlas-init` and come back.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`. `$ATLAS/README.md` missing → take the dirty-init path from the precondition above before continuing.

### 2. Parse the domain argument

- **Domain** — `/atlas-tools <domain>` supplies it directly; don't re-ask. Bare `/atlas-tools` asks "which domain?" A domain is a short lowercase noun describing what the tool does, not a brand name — `validation`, not `zod`.
- Only strategic domains belong in `tools/` — a choice that sets a pervasive implementation pattern or would cost a major rewrite to reverse (UI primitives, forms, validation, auth, routing, persistence, environment, migrations, and their kin). The gate is **domain ownership**, not whether the thing is a library: a CLI, a task runner, or an env tool owns a domain as squarely as a framework does, and the surface is about what this project standardised on for a given concern. What doesn't earn an entry is a tool that owns no domain — a logger, a date helper, a lint plugin sit inside someone else's domain rather than defining one. If picking differently later wouldn't really hurt, it isn't strategic; say so instead of registering it.
- Reuse an existing key when one fits rather than coining a near-duplicate. Common domains worth checking before minting a new one:

| Domain | Covers |
|---|---|
| `validation` | runtime schema validation |
| `orm` | database query / migration layer |
| `testing` | unit + integration test runner |
| `http-client` | server-side HTTP fetching |
| `logging` | structured logging |
| `forms` | UI form state |
| `linting` | code linter + formatter |
| `package-manager` | dependency installation |
| `auth` | authentication / session |
| `state` | client-side state |
| `date` | date / time library |
| `cache` | app-level cache |
| `branch-policy` | which branch PRs target, what each long-lived branch accepts, merge method, release PRs |
| `dev-stack` | running the app and its services for local work and tests |

- None of the listed keys fit → coin a new one in the same style: lowercase noun-of-purpose, hyphenated if it's more than one word.

### 3. Generate the slug

Kebab-case the domain — lowercase, collapse every run of non-alphanumeric characters to a single `-`, trim leading/trailing `-`. Same rule every other surface's slug follows. Unlike a context `title` or a vocabulary `term`, a domain has no separate human-readable label — the frontmatter `domain` field IS the slug, so write the normalized string into both the filename and the `domain` field rather than keeping the user's original casing or spacing (`HTTP Client` → `http-client`, in the filename and in the frontmatter alike). Show the generated slug and let the user override it before anything gets written.

### 4. Check whether the entry exists — this is the branch

Check whether `$ATLAS/tools/<slug>.md` already exists, then reconcile it against the manifests and the real imports for this domain — an entry read without checking the source is a lookup that can hand back a stale answer:

| atlas | Source | Do |
|---|---|---|
| nothing | nothing | ask for the approved choice |
| nothing | one tool | ask whether it's approved |
| a tool | same tool | agree — don't re-ask |
| anything | two or more, or a mismatch | ask: migration drift, or intentional coexistence? |

- **Exists, source agrees, no explicit ask to change it** → this is a read. Skip to Read-mode behavior below, then Report. Existence alone is never a prompt to reconsider.
- **Exists, source disagrees or shows a second tool for the domain** → surface the mismatch before answering the lookup: is this migration drift (the atlas is stale, the approved pick actually changed) or intentional coexistence (both are meant to be in use, with a real boundary between them)? Continue to step 5 with whichever the user confirms.
- **Exists, and the user explicitly wants to change it** — swap the approved pick, add an alternative that was just tried, update the reason — → this is a write against the existing file. Read its current frontmatter and body, show them, ask what changes, then continue to step 5.
- **Missing** → this is a new entry. Before writing, scan `$ATLAS/tools/*.md` domains for a close fit — a synonym or a narrower/broader version of the same need (`schema-validation` when `validation` already exists). A real match → say so, offer to use or edit that file instead of forking a near-duplicate — [the entry format](../atlas-init/references/entry-format.md)'s forbidden patterns name this exact case. No match → continue to step 5.

The resulting entry either names the approved tool and says what the rejected alternatives were, or defines the explicit boundary that justifies coexistence — two form libraries in one repo is a reconciliation question for the user, never a silent pick.

### 5. Collect approved, alternatives, reason, and usage notes

`branch-policy` has its own fields: collect `prBase`, `branches`, and `release` in the schema from [the entry format](../atlas-init/references/entry-format.md), proposing values the way `atlas-init` Pass 2 infers them. Skip `approved`, `alternatives`, and `reason`. In step 4, its source is the repo's branches and merged PRs, not manifests and imports.

- **Approved** — always ask: "what should the project use for `<domain>`?" When the domain is a well-known category, offer 2-3 sensible defaults inline based on the project's existing stack rather than asking the user to name one blind.
- **Alternatives** — ask what else was considered, or what's already used elsewhere in the repo for the same need. Optional list of strings — omit the key if there's nothing to list.
- **Reason** — ask for one sentence on why the alternatives lost, not why the approved pick is good — that's what usage notes are for. Optional.
- **Usage notes (body)** — the free prose: how to use it, an install command if one's worth recording (there's no dedicated frontmatter field for that), `[[related-context-slug]]` links to a `context/` decision that explains the pick — a wiki-link resolves by slug alone, so it never names the kind folder the target sits in. Optional, but worth writing once there's anything real to say.
- **Vision check** — `$ATLAS/vision.md` present → judge whether the pick diverges from what it says. Divergence → propose one line naming it for the body prose (this surface has no `tension:` frontmatter key — that's context-only), for the user to confirm, edit, or drop. **The entry lands either way** — divergence is never grounds to reject or renegotiate the pick.

### 6. Write the file

Full frontmatter every time — this is an overwrite, not a patch. Keep every other frontmatter key the existing entry carries — `project` in `issue-tracker`, the operation keys in `dev-stack` — since another skill reads them:

```yaml
---
domain: forms
approved: "@tanstack/react-form"
alternatives: [react-hook-form]     # optional
reason: brief why-not                # optional
---

Usage notes. `[[related-context-slug]]` links.
```

`domain` and `approved` are the only required fields, except on `branch-policy`, which is written in its own schema. Include `alternatives` or `reason` only when actually supplied — omit the key rather than writing an empty list or an empty string. No history field, ever.

### 7. Report

- **Read path** — state the domain, the approved pick, and the file's path. That's the answer; nothing else to do.
- **Write path** — state what happened (created or edited), the path, and the slug. If the atlas is git-tracked (the `.gitignore` carve-out from [the entry format](../atlas-init/references/entry-format.md) is in place), name `/commit` as the next step; an overwrite nobody commits leaves no trail even on a tracked atlas. Untracked atlas (the default) → nothing to commit, the file itself is the only copy.

## When to add a tools entry

Reading is the cheap, habitual half — a lookup, a plain `ls $ATLAS/tools/`, or this skill's own read path. Writing — creating or editing — is for the moment the registry itself needs to change:

- **The pick got debated** — the approved tool for a domain was actually discussed, not just chosen by whoever wrote the first line of code. Worth recording so the debate doesn't reopen next time someone reaches for that domain.
- **A domain has two competing choices in different packages** — one workspace package already uses one library for a need, another package reaches for a different one for the same need. Pin down which is canonical repo-wide and record the other as an alternative that lost.
- **An alternative was tried and rejected** — the project actually attempted something and moved off it. `alternatives` + `reason` capture that so nobody re-proposes the same rejected pick the next time the domain comes up.

None of these fitting is a real answer too — the first time an unregistered domain shows up mid-task, step 5's plain interview is enough; a domain nobody's ever debated doesn't need more than the obvious pick recorded.

## Read-mode behavior

When `$ATLAS/tools/<slug>.md` already exists, this is a lookup, not a prompt — the entire point of registering a domain once instead of re-deciding it on every use. Report:

- `approved` — the headline answer, the reason the caller invoked this skill in the first place. For `branch-policy`, report `prBase`, `branches`, and `release` instead.
- `alternatives` — if present, what else was considered.
- `reason` — if present, why the alternatives lost.
- The body prose — usage notes, install commands, `[[wiki-links]]` to related decisions, whatever's there.

Don't prompt for changes. An existing entry means the project already decided; re-asking "still want this?" on every lookup defeats the registry. Only fall through to the write path (step 5 onward) when the user explicitly says the pick needs to change.

## Forbidden patterns

- Writing to `tools/` when `$ATLAS/README.md` doesn't exist — that's `/atlas-init`'s job.
- Forking a second domain file for a need an existing domain already covers. Edit the existing file in place instead.
- Prompting to change an existing entry when nobody asked — read mode is a lookup, not a renegotiation.
- Reporting a read-mode answer without checking it against the manifests and the real imports — a stale entry handed back unreconciled is a wrong answer delivered confidently.
- Picking silently when the atlas and the source disagree, or when two tools serve one domain. That's a reconciliation question for the user.
- Inventorying dependencies — a `tools/` entry is for a choice that sets a pervasive pattern or would be expensive to reverse, not for every package.
- Writing `reason` as praise for the approved pick. `reason` explains why the alternatives lost; praise for the winner belongs in the usage-notes body, if anywhere.
- Adding a frontmatter field beyond `domain`, `approved`, `alternatives`, `reason`, and the ones [the entry format](../atlas-init/references/entry-format.md) gives that domain — an install command, a rationale-for-approved, or a vision-divergence note goes in the body prose, not a new key. `tension:` is a context-surface field; it does not exist here.
- Rejecting or renegotiating a pick because it diverges from the vision — divergence gets named in the body, never used as a veto.
- An empty-list `alternatives: []` instead of omitting the key entirely.
- An `updates:` / `update:` history field, or any hand-maintained audit trail, on any entry. There isn't one — git is the only history mechanism.
- Touching `context/` or `vocabulary/` — those are `/atlas-update` and `/atlas-modeling`.
- Retiring or deleting an entry here — that's `/atlas-cleanup`'s job, not this skill's.
