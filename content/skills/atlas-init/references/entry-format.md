# atlas entry format

The frontmatter schema for each surface, the `kind` taxonomy, and the tracking
opt-in. Read it before writing any entry.

`vision.md` at the atlas root is **not** an entry and follows none of this —
no frontmatter, no slug, no kind. It's the anchor doc the entries serve,
written per [vision](vision.md). What entries owe it is the `tension:` field
below.

Filename is a kebab-case slug. The slug identifies the entry — two entries never
share a slug within the same surface, and on `context/` that means across every
kind folder, not just within one.

## Context — `context/<kind>/<slug>.md`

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
tension: violates precision-first — X because Y   # optional — divergence from vision.md
---

# {title}

Prose body.
```

`title` and `kind` are required, and `kind` also decides the folder — `kind:
pitfall` means `context/pitfall/<slug>.md`, no exceptions. `trigger`, `appliesTo`,
and `relatedTerms` are optional match surfaces `atlas-recall` searches against —
an entry with none of the three is invisible to auto-consultation, findable only
by browsing the directory.

`url` is where an agent goes to read more: an internal docs site, a package
registry page, a Swagger UI, a dashboard, an upstream repo. It carries the link
an agent would otherwise have to be told every session. Most natural on `kind:
reference`, but any entry may carry one — a `pitfall` pointing at the upstream bug
report is a good use. Anything requiring a token to reach pairs with an entry in
`credentials/`; put the link here and the secret there, never both in one place.

## Vocabulary — `vocabulary/<term-slug>.md`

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

`term` names the concept being disambiguated; `canonical` is what to call it
instead. `avoid` lists names that should never be reintroduced.

## Tools — `tools/<domain-slug>.md`

```yaml
---
domain: forms
approved: "@tanstack/react-form"
alternatives: [react-hook-form]
reason: brief why-not
---

Usage notes. `[[related-context-slug]]` links.
```

One file per domain (`forms`, `orm`, `validation`, `http-client`, `environment`,
`migrations`, …). `reason`
documents why the alternatives lost, not why the approved pick is good — that's
what the usage notes are for.

### Required tools entries

```yaml
# .agents/atlas/tools/issue-tracker.md  (extends the existing schema)
domain: issue-tracker
approved: ekkoos             # ekkoos | linear | jira | github-issues | none
alternatives: [linear, github-issues]
reason: why the alternatives lost
project: EKK                 # project key new tickets are filed under; omitted when approved: none
keyFormat: "EKK-<n>"         # how a ticket key looks in branches and commits; omitted when approved: none
access:                      # how an agent connects, tried in order; [] when approved: none
  - kind: mcp                # mcp | cli | api
    server: ekkoos           # kind mcp: the MCP server name
  # - kind: cli
  #   command: jira          # kind cli: the command to run
  # - kind: api
  #   url: https://…         # kind api: base URL; the token lives in the
  #   credential: jira       #   atlas credentials/ directory under this name
```

```yaml
# .agents/atlas/tools/branch-naming.md  (see below for when it is written)
domain: branch-naming
approved: "<key>/<slug>"     # pattern when the work has a ticket
withoutTicket: "<slug>"      # pattern when it doesn't; never contains <key>
slug:
  case: kebab                # kebab | snake
  words: 2-5                 # word count range for <slug>
alternatives: ["ekko/ekk-<n>-<slug>"]
reason: why the alternatives lost
```

```yaml
# .agents/atlas/tools/branch-policy.md
domain: branch-policy
prBase: main                 # where /pr opens a branch no accepts pattern names; one of branches[].name
branches:                    # long-lived branches only
  - name: main
    accepts: ["*"]           # branch names or globs that may open a PR into it
    method: squash           # merge | squash | rebase
release:                     # omitted when the repo has no release PRs
  from: "release-*"          # branch name or glob a release PR comes from
  into: main                 # the branch a release PR merges into; one of branches[].name
  method: merge              # merge | squash | rebase
```

`branch-policy` records a policy, not a tool, so it is the one entry with no
`approved`, `alternatives`, or `reason`. For a PR from `release.from` into
`release.into`, the `release` section replaces that branch's `accepts` and
`method`. A repo with a permanent staging branch, where only releases and hotfixes
reach `main`, looks like this:

```yaml
domain: branch-policy
prBase: staging
branches:
  - name: main
    accepts: ["hotfix/*"]    # [] when only release PRs may open into it
    method: squash
  - name: staging
    accepts: ["*"]
    method: squash
release:
  from: staging
  into: main
  method: merge
```

In `accepts` and `from`, `*` matches any characters, `/` included, so `"*"` accepts
every branch.

#### Base for a branch

Take the first that applies:

1. The branch matches `release.from` → `release.into`.
2. A branch's `accepts` names this one by a pattern other than `*` → that branch.
   With `hotfix/*` under `main`, a hotfix branch goes to `main` even when `prBase`
   is `staging`. Where `prBase` is among several, `prBase`; otherwise ask.
3. Anything else → `prBase`.

The entry tells agents what to do; it changes no setting on the Git host.

Evidence for its values: `git branch -r`, `git log --merges --oneline -50`, the bases of recent PRs (`gh pr list --state merged --limit 50 --json baseRefName,headRefName`), and the merge methods the host allows (`gh api repos/{owner}/{repo} --jq '{default_branch,allow_merge_commit,allow_squash_merge,allow_rebase_merge}'`).

Every atlas should have all three files. [The interview](interview.md) always asks
about them; [the scan](scan.md) writes each one only when the repo shows the answer.

## Kind taxonomy

```
decision   — non-obvious architecture / design choice with tradeoff
pitfall    — past incident, surprising behavior, footgun
constraint — hard requirement (compliance, contract, cost, deadline)
reference  — pointer to external system + purpose
```

Each value is also the name of the folder its entries live in under `context/`.

Deliberately absent: `fact`, `convention`, `doc`, `dependency`, `stakeholder`.
Facts are visible from code. Conventions live in the rules layer, except branch naming and branch policy, which go in `tools/branch-naming.md` and `tools/branch-policy.md` because the harness and several skills need them per repo. Docs are body
links. Dependencies split into `reference` (external service) and `tools/`
(approved tool per domain — a CLI or workflow tool owns a domain just as an
importable library does). `stakeholder` retired outright — ownership has no use
case distinct from what a `reference` entry or the repo's own README/wiki
already documents, so carrying it as a fifth kind only widened the author's
decision surface for no real gain. File an ownership fact as `reference` naming
the owner instead.

## Migrating an existing atlas off `gotcha` / `stakeholder`

An atlas seeded before this change carries the old kind names. Bring it
current:

1. `git mv context/gotcha context/pitfall` (or a plain `mv` on an untracked
   atlas) — one directory rename, no entry content changes.
2. In every moved file's frontmatter, change `kind: gotcha` to `kind: pitfall`.
3. For any `context/stakeholder/` entries: refile each as `kind: reference`
   naming the owner in its body, or delete it if the ownership fact is already
   captured elsewhere (a README, a CODEOWNERS file). Remove the now-empty
   `context/stakeholder/` folder.
4. Leave slugs untouched — the rename only touches the `kind` field and the
   folder it lives in, not the filename. `[[wiki-links]]` and `relatedTerms`
   resolve by slug alone, so they keep resolving through the move. The one
   exception is an entry whose *slug itself* contains the word `gotcha`
   (`context/gotcha/some-gotcha-slug.md`) — that slug is unaffected by this
   migration and stays as-is unless renamed separately.

## `trigger` field

Every context entry carries an optional `trigger` — a one-line phrase naming when
it's relevant (`"when designing a form"`, `"when editing convex/http.ts"`).
`atlas-recall` matches queries against it.

Every new entry SHOULD have a trigger. Missing = effectively invisible to
auto-consultation.

## `tension` field

Context entries carry an optional `tension` — a one-liner naming how the entry
diverges from what `$ATLAS/vision.md` says (`"violates advisory-only: blocks
merge on secrets because compliance requires it"`).

**Tension never blocks recording.** An entry that diverges from the vision is
exactly what a future agent most needs to know exists — the alternative is an
atlas that silently pretends the vision holds everywhere, which is worse than
no vision. The writing steps check each candidate against `vision.md` when one
exists; on divergence they *propose* a `tension:` line for the user to confirm,
and the entry lands either way. No vision doc → no check, no field.

The field is context-only. A `vocabulary/` or `tools/` entry that diverges
names the tension in its body prose instead — those schemas gain no new key.

`atlas-recall` prints `tension:` on matched entries, and `/atlas-init cleanup` flags
a `tension:` line stranded by a vision rewrite.

## Opting in to tracking

Tracking is a per-repo choice. Some projects commit their atlas so it survives a
fresh clone; others keep it on one machine. Skills behave identically either way
— only the tracking changes.

A project that wants to commit its knowledge adds a `.gitignore` carve-out. It
must be **stepwise** — re-include each directory level, then its contents:

```gitignore
.agents/*
!.agents/atlas/
.agents/atlas/*
!.agents/atlas/context/
!.agents/atlas/vocabulary/
!.agents/atlas/tools/
!.agents/atlas/README.md
!.agents/atlas/vision.md
# ...but never the secrets inside it.
.agents/atlas/credentials/
```

**That last line is not optional.** Un-ignoring the atlas re-includes everything
under it, `credentials/` included — carve the atlas out without it and the next
commit ships every bearer token in the file.

The obvious two-line form does **not** work:

```gitignore
# ✗ silently does nothing
!.agents/atlas/
!.agents/atlas/**
```

Git will not re-include a file whose parent directory is excluded — it never
descends into an ignored directory, so a negation below one can never match.
This fails against both `.claude/` and `.claude/*`, and it fails **silently**:
no warning, no error, the files just stay untracked. A repo can carry that
carve-out for months believing its atlas is committed.

**Verify rather than assume**, on both counts. Run `git check-ignore -q` against
a real *file* path, never a directory. Exit 0 means ignored and exit 1 means
not ignored. Don't use `-v`: it also prints the rule that re-includes a file, so
output doesn't mean ignored.

```sh
git check-ignore -q .agents/atlas/context/<kind>/<entry>.md; echo $? # must print 1
git check-ignore -q .agents/atlas/credentials/creds.json; echo $?    # must print 0
```

`git status --porcelain .agents/atlas/` must never list anything under
`credentials/`. No other changes are needed — skills behave identically; only
the tracking changes.

## Tracked-only audit

No audit-history field, on any surface, ever — one frontmatter shape regardless
of tracking status. Every write overwrites the target file in
place.

History exists only when the atlas is git-tracked (the opt-in above): `git log -p
<file>` holds every prior state. A default, untracked atlas has no history — an
overwrite is final, accepted in exchange for one shape everywhere instead of a
tracked/untracked branch on every entry.

## Forbidden patterns

- Adding a hand-maintained history field to any entry's frontmatter — git is the
  only history mechanism; there's nothing to maintain by hand.
- Using a `kind` outside the four allowed values.
- Writing a context entry anywhere but `context/<kind>/`, including flat at the
  `context/` root — the folder is derived from `kind`, so a mismatch is a move,
  never a frontmatter edit.
- Dropping the `kind` field because the folder already says it. Both carry it,
  and they must agree.
- Reusing a slug that another kind folder already holds — `context/` slugs are
  unique surface-wide because links resolve by slug alone.
- Scaffolding empty kind folders. A folder exists because an entry put it there.
- A second file for a term/domain/decision that already has one — edit the
  existing file in place instead of forking a near-duplicate.
