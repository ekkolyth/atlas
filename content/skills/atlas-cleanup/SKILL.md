---
name: atlas-cleanup
description: "[atlas] use when the atlas needs a drift scan — stale globs, dead links, duplicate slugs — after refactors or vision reruns"
---

Walks every entry across `context/`, `vocabulary/`, and `tools/` looking for drift no single entry's author can see from inside that entry — `credentials/` is out of scope for every check here, never flagged, never pruned, never read, and `vision.md` is never itself a finding: this skill reads it as the reference for the tension check but never edits or flags the doc (revising it is `/atlas-vision`'s rerun flow) — an `appliesTo` glob that matched real files when it was written but matches none now, a `relatedTerms` slug or `[[wiki-link]]` pointing at an entry that's since been renamed or removed, two entries claiming the same slug, a vocabulary entry nothing in `context/` ever refers back to, a tool domain whose `approved` dependency doesn't turn up anywhere in the tracked tree, a `tension:` line referencing something the vision no longer says. Every one of those is cross-entry by nature: it depends on the rest of the atlas, on the vision, or on the codebase, and all three keep moving after an entry is written. Different job from `atlas-recall`, too — recall answers "what's relevant to this task," cleanup answers "is everything on record still accurate." Seven checks run every time, plus an eighth — dead `url` links — that's opt-in because it means live network requests: one finding format, one prompt per finding — delete, keep, or edit — and nothing gets touched until a human answers that prompt for that specific finding. This is maintenance, not gatekeeping: user-invoked, run periodically, never fired as another skill's preflight.

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.
- An atlas already scaffolded at the resolved location (`$ATLAS/README.md` present). Missing → stop, tell the user to run `/atlas-init` first.
- At least one entry somewhere across `context/`, `vocabulary/`, `tools/`. A scaffolded-but-empty atlas → report `atlas is empty — nothing to clean up` and stop — the same two-state distinction `atlas-recall` makes before treating an empty atlas as an error.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`. `$ATLAS/README.md` missing → stop per the precondition above.

### 2. Collect entries

Same batched pass `atlas-recall` uses: for each of `context/`, `vocabulary/`, `tools/`, list every `*.md` file and parse its frontmatter with `gray-matter`. `context/` files its entries in a folder per `kind`, so that listing recurses; `vocabulary/` and `tools/` are flat.

```ts
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import matter from 'gray-matter'

const surfaces = ['context', 'vocabulary', 'tools'] as const
const entries: { surface: string; path: string; data: Record<string, unknown>; content: string }[] = []
for (const surface of surfaces) {
    const dir = join(process.env.ATLAS ?? '', surface)
    if (!existsSync(dir)) continue
    const names = readdirSync(dir, { recursive: surface === 'context' })
    for (const name of names.filter((n) => n.endsWith('.md'))) {
        const path = join(dir, name)
        const { data, content } = matter(readFileSync(path, 'utf8'))
        entries.push({ surface, path, data, content })
    }
}
```

One pass gives every entry's fields — `appliesTo`, `relatedTerms`, `approved` — plus every body, without re-reading a file per check. All six checks below run against this same collected set.

### 3. Run the seven hygiene checks

| # | Check | Surface scanned | Flags when |
|---|---|---|---|
| 1 | Stale `appliesTo` | `context/`, `vocabulary/` | every glob in the list matches zero files in the tracked tree |
| 2 | Dead `relatedTerms` | `context/` | a listed slug has no `vocabulary/<slug>.md` |
| 3 | Orphan vocab | `vocabulary/` | no `context/` entry's `relatedTerms` names this slug, and no `context/` body contains `[[this-slug]]` |
| 4 | Orphan tools | `tools/` | the `approved` value appears in zero tracked files outside the atlas itself |
| 5 | Duplicate slug | `context/` | two entries anywhere under `context/` share a filename slug, including across kind folders |
| 6 | Dangling wiki-link | all three | a `[[slug]]` in a body resolves to no entry on any surface |
| 7 | Stale `tension` | `context/` | a `tension:` line references something `vision.md` no longer says — or there's no `vision.md` at all |

`credentials/` never appears in any of the seven — it isn't an entry surface, so there's nothing here for it to be flagged, pruned, or even opened for. `vision.md` is check 7's reference text, never its target.

Mechanics for each are in Per-check detail below.

### 3b. Offer the dead-url check

An eighth check exists — entries carrying a `url` field whose link no longer resolves — but it makes a live HTTP request per URL, so it doesn't run automatically with the seven above. Ask: "Also check `url` fields for dead links? This makes a network request to each one. (yes/no, default no)." No → skip straight to step 4 with whatever the seven checks found. Yes → run it, per Per-check detail below, and fold its findings into the same numbered list.

### 4. Present findings

Group by check, not by file — a reader deciding whether the stale-`appliesTo` findings are a real problem this run wants to see all of them together, not interleaved with orphan-tool findings. Number continuously across all groups (not restarting per group) so step 5 can refer to a finding by number:

```
Stale appliesTo (2)
1. context/decision/tus-upload-flow.md — "apps/web/src/lib/tus/**" matches nothing
2. vocabulary/budget-entry.md — "packages/core/src/data/budget-old/**" matches nothing

Dead relatedTerms (1)
3. context/decision/subscription-billing-cycle.md — relatedTerms: "bill-entry" has no vocabulary/bill-entry.md

Orphan vocab (1)
4. vocabulary/quest-tint.md — no context relatedTerms or [[quest-tint]] wiki-link anywhere

Orphan tools (1)
5. tools/state.md — approved "zustand" appears in zero tracked files

Duplicate slug (1)
6. context/pitfall/upload-retry.md — slug "upload-retry" also claimed by context/decision/upload-retry.md

Dangling wiki-link (1)
7. context/decision/tus-upload-flow.md — [[chunk-size]] resolves to no entry

Stale tension (1)
8. context/decision/merge-block-on-secrets.md — tension "violates advisory-only" but vision.md no longer claims advisory-only

Dead url (1)
9. context/constraint/discord-webhook-limits.md — url "https://old-internal-docs/x" did not resolve
```

The last group only appears when step 3b ran.

Zero findings across every check that ran → report `atlas-cleanup: N entries checked — clean` and stop; there's nothing to prompt.

### 5. Prompt per finding

Walk findings in the order presented, one prompt per finding, no bulk shortcut. A delete here removes real content, and every one of the checks has a different false-positive rate (see Per-check detail) — a "confirm the first one, batch-apply the rest" shortcut isn't safe when the findings aren't uniform. For each finding, ask delete / keep / edit — see Prompt shape for what each answer does.

### 6. Apply confirmed changes

Write every confirmed change batched per file — an entry with two stale `appliesTo` globs gets both removed in one write, not two. Frontmatter fixes (checks 1, 2, 7, and 8) round-trip through the same library used to read them: mutate `data.appliesTo`, `data.relatedTerms`, `data.tension`, or `data.url` in place, then `matter.stringify(content, data)` to rewrite the file. Body fixes (check 6) rewrite the prose and leave the frontmatter alone. A rename (check 5) writes the new path and deletes the old one. Whole-entry fixes (checks 3 and 4) delete the file outright. `keep` writes nothing.

One answer in a run can invalidate another: an `edit` that repoints a `relatedTerms` at a vocabulary slug a later `delete` then removes leaves a fresh dangling reference. Re-check every reference touched this run — `relatedTerms`, wiki-links, and the slugs a rename moved — against the atlas as it stands after the last write, and fix anything the run itself broke before reporting.

### 7. Report

State per-check finding counts and how many of each got deleted / kept / edited. If the atlas is git-tracked (the `.gitignore` carve-out from [the entry format](../atlas-init/references/entry-format.md) is in place), name `/commit` as the next step — deletions and edits are as real as any other write, and an untracked atlas has nothing to commit regardless.

## Per-check detail

### 1. Stale `appliesTo`

Scope: `context/` and `vocabulary/` entries carrying an `appliesTo` list. `tools/` has no such field — a domain isn't file-scoped, per [the entry format](../atlas-init/references/entry-format.md)'s tools schema — so there's nothing to check there.

Mechanic: enumerate the tracked tree once with `git ls-files` from `$REPO_ROOT`, then for each glob in each entry's `appliesTo`, test it against every tracked path with `Bun.Glob(pattern).match(path)` — the same direction `atlas-recall` already uses to match `--files` input against `appliesTo`. A glob that matches zero tracked paths is stale. `git ls-files` and not a raw filesystem walk on purpose: a glob like `apps/web/dist/**/*.js` could spuriously read as "still matches" against gitignored build output sitting on disk even after the source it actually meant is long gone. `git ls-files` only returns what the repo tracks, so a stale glob reads as stale even when disk clutter would otherwise mask it. One enumeration call serves every entry's every glob, not one call per glob.

Finding text: entry path, surface, and the specific glob(s) that matched nothing — an entry with three globs and one stale one reports only the stale one.

False-positive risk: a glob for a file mid-rename on an open branch, or a path intentionally scoped to a directory that's a planned migration target and doesn't exist yet. `keep` is the right answer for either — this check can't tell "gone for good" from "not there yet."

### 2. Dead `relatedTerms`

Scope: `context/` entries carrying a `relatedTerms` list.

Mechanic: for each slug listed, check whether `vocabulary/<slug>.md` exists. The entry's author can't catch this one on their own — a `relatedTerms` slug is correct the day it's written and only goes dangling later, when a *different* file gets renamed or removed by someone who never opened this entry.

How this arises in practice: `atlas-modeling`'s edit-vs-create branch renames a vocabulary slug by writing the new file and deleting the old one, but doesn't cascade into every `context/` entry that referenced the old slug — so a rename anywhere in `vocabulary/` can leave `relatedTerms` dangling in `context/` until something goes looking.

Finding text: the context entry's path, and the specific dead slug(s) in its `relatedTerms` list.

### 3. Orphan vocab

Scope: every `vocabulary/<slug>.md` entry.

Mechanic: for each vocabulary slug, scan every `context/` entry's `relatedTerms` list for that slug, and every `context/` entry's body for a `[[slug]]` wiki-link. Zero of either, across every `context/` entry → orphan. Scoped to `context/` specifically because `relatedTerms` is a context-only field per [the entry format](../atlas-init/references/entry-format.md)'s schema — that's the documented way something points at a vocabulary entry. This check doesn't also scan `tools/` bodies for incidental wiki-links into `vocabulary/`; the worked schema example wiki-links from a tools entry to a context slug, not a vocabulary one, so that's not the established pattern.

Finding text: the vocabulary entry's path and term.

False-positive risk here is structural, not incidental: `vocabulary/` exists as a disambiguation dictionary — something to grep or browse when a name is confusing — and plenty of legitimate terms never accumulate a backlink because nothing ever needed to cite them formally. Zero backlinks is a candidate for review, not a verdict. `keep` should be the expected, common outcome for this check, not the exception.

### 4. Orphan tools

Scope: every `tools/<domain-slug>.md` entry except `branch-policy`, which has no `approved` value.

Mechanic: `git grep -F -- "<approved>"` from `$REPO_ROOT` for each entry's `approved` value — fixed-string, since a package name like `@tanstack/react-form` carries characters (`@`, `/`) that a plain-text grep should match literally, not interpret as regex. Discard any hit whose path falls under `$ATLAS` before counting — the entry's own frontmatter (and any other domain's usage notes that happen to mention the same package in passing) always contains the string, which would otherwise make every domain trivially "in use" against itself. Zero hits outside the atlas anywhere in the tracked tree → flag. Searching the whole tree, not just source files, is deliberate: a dep can be legitimately in use through a manifest entry or a CI/lint config with no source-level import at all — restricting the search to source files would misflag exactly those.

Finding text: the domain and the `approved` value that produced zero hits.

False-positive risk: the brief's own wording hedges this one — "may be obsolete," not "is obsolete." A dep invoked only via a binary on `PATH`, a transitive dependency doing the real work under a wrapper, or a package whose name in `approved` doesn't literally match its import specifier all read as zero hits while still being very much in use. This is the fuzziest of the automatic checks — treat a finding here as worth a second look, not as evidence on its own.

### 5. Duplicate slug

Scope: every entry under `context/`, across every kind folder.

Mechanic: group the collected `context/` entries by filename slug and flag any slug claimed by more than one file. Slugs are unique across the whole of `context/`, not just within a kind folder, because `[[wiki-links]]` and `relatedTerms` resolve by slug alone — two files sharing one makes every reference to it ambiguous. `vocabulary/` and `tools/` are flat, so a duplicate there is impossible: the filesystem already rejects it. `context/` is the only surface where the kind folders let two files claim one slug.

How this arises in practice: a `kind` change relocates an entry — `atlas-update` writes `context/<new-kind>/<slug>.md` and is supposed to delete the old file. When the delete is skipped, both copies survive under one slug. It also happens when two entries get written in separate sessions and neither author saw the other's folder.

Finding text: both paths, and the slug they share.

The fix is almost never `delete` on one of them wholesale — check whether they're the same entry duplicated by a missed relocation (delete the stale copy) or two genuinely different entries that collided (rename one). `edit` covers the rename: write the entry at its new slug, delete the old path, and repoint every `relatedTerms` and `[[wiki-link]]` that named the old slug.

### 6. Dangling wiki-link

Scope: the body of every entry, on all three surfaces.

Mechanic: match `[[…]]` in each collected body and check the named slug against the slugs collected in step 2 — a wiki-link resolves if any surface has an entry with that slug. Same cross-entry problem as check 2: the link was live when written and broke when something else moved.

Finding text: the entry's path and the specific unresolved slug(s).

False-positive risk: a link written ahead of the entry it points at, in a run where the target was planned but never got written. `edit` — either point it somewhere real or write the missing entry — is usually better than dropping the link and losing the intent.

### 7. Stale `tension`

Scope: `context/` entries carrying a `tension` field.

Mechanic: read `$ATLAS/vision.md` once, then for each `tension:` line judge whether what it names is still something the vision actually asserts. This is the one judgment-based check in the automatic pass — there's no string to grep, because a tension line paraphrases the vision rather than quoting it. No `vision.md` at all while entries carry `tension:` lines → flag every one of them (the field is defined as divergence *from the vision*; with no vision, the field is dangling by construction).

How this arises in practice: `/atlas-vision`'s rerun flow rewrites sections of the vision, and nothing cascades into the entries whose `tension:` lines were written against the old text — which is exactly why that flow recommends running this skill afterwards.

Finding text: the entry's path, the `tension` value, and one line on what the vision now says instead (or that no vision exists).

False-positive risk: paraphrase distance — a tension line worded loosely can read as stale against a vision that still means the same thing. `keep` is the right answer there; `edit` (reword the line against the current text) when the divergence is real but the reference drifted. Treat a finding here as worth a second look, not a verdict.

### 8. Dead `url` — opt-in, step 3b only

Scope: any entry, on any surface, carrying a `url` field. Only runs when the user confirms in step 3b — every other check reads the repo; this one makes outbound HTTP requests, which is enough of a different risk profile that it doesn't get bundled into the default pass silently.

Mechanic: for each `url`, issue a request and treat a non-2xx status, a connection failure, or a redirect to an obvious "not found" / "moved" page as a hit. A 2xx response is not proof the *content* the entry cited is still there — a docs site that redirects a dead page to its homepage with a 200 still reads as fine here. State the raw result (status code or error) in the finding rather than asserting certainty either way.

Finding text: the entry's path, surface, and the `url` value plus what the request returned.

False-positive risk: an internal-only URL (VPN-gated docs, a localhost dashboard) fails from wherever this runs even though it's fine for anyone actually on that network. `keep` is the right answer whenever the failure looks like a reachability problem rather than the link being genuinely gone.

## Prompt shape

Three options, every finding, no bare yes/no:

- **delete** — remove exactly what the finding named. For checks 1, 2, 7, and 8 (frontmatter findings), that's the specific stale glob, dead slug, stale `tension` line, or dead `url`: pull it out (or, for `tension` and `url`, drop the key), rewrite the entry's frontmatter, leave everything else on the entry untouched. For check 6, it's the dangling `[[wiki-link]]` itself, removed from the body prose. If removing it empties a list, drop the key entirely rather than writing `appliesTo: []` or `relatedTerms: []` — the same empty-list rule [the entry format](../atlas-init/references/entry-format.md) states everywhere else applies here too. For checks 3 and 4 (whole-entry findings), delete removes the entry's file outright; there's no smaller unit to remove. Check 5 has no delete that's safe by default — deleting one of two files sharing a slug destroys a real entry whenever the collision was two distinct entries rather than a missed relocation, so confirm which case it is before answering delete.
- **keep** — the finding is real but not a problem. No write happens. Expected to be the common answer for checks 3, 4, 7, and 8 especially, given how hedged all four are (see Per-check detail).
- **edit** — the finding is real but the fix isn't a deletion. For check 1, rewrite the glob to match where the code actually moved to, instead of declaring the old path dead. For check 2, repoint the slug at the vocabulary entry it should have followed after a rename, instead of just dropping the reference. For check 5, rename the colliding entry and repoint everything that named the old slug. For check 6, point the link at the entry it meant, or write the entry it was waiting on. For check 7, reword the `tension` line against the current vision text — never edit `vision.md` itself to make the finding disappear. For check 8, replace the `url` with wherever the content actually moved to, instead of dropping the pointer entirely. For checks 3 and 4, edit means changing the entry's own content — tightening a vocabulary definition, updating a tool's usage notes — rather than deleting the file. It does not mean creating a new backlink elsewhere solely to un-orphan the entry and make the finding disappear.

Whatever the answer, it lands on the same file `atlas-update`, `atlas-modeling`, or `atlas-tools` would otherwise own — this skill writes the fix directly rather than handing off to those skills mid-session, but the frontmatter shape it produces is identical to what they'd write.

## When to run

No automatic trigger — user-invoked maintenance, not something another skill fires as preflight (that's `atlas-recall`'s job). Reach for it:

- **Periodically** — monthly is a reasonable default cadence for a repo with regular atlas writes; less often for one that rarely changes.
- **After a refactor that moves or deletes files** — anything with an `appliesTo` scoped to the moved paths is now a candidate for check 1.
- **After retiring a domain or a dependency** — the `tools/` entry for that domain is now a strong candidate for check 4, and any vocabulary or context entries that existed only to explain the retired thing are candidates too.
- **After a vision rerun** — `/atlas-vision` recommends it outright: every `tension:` line written against the old text is now a candidate for check 7.

Not a substitute for writing a well-formed entry in the first place — the frontmatter schema in [the entry format](../atlas-init/references/entry-format.md) is what each write follows, and nothing here rescues an entry written against the wrong shape. This skill looks for decay that only shows up after time passes or code moves — nothing here is a reason to run it more often than the codebase itself changes.

## Forbidden patterns

- Deleting, editing, or otherwise changing any entry without a per-finding delete / keep / edit answer — no auto-delete, and no confirm-the-first-then-batch-apply-the-rest shortcut. A delete removes real content; every finding needs its own answer, regardless of how earlier ones in the same run went.
- Treating "orphan" (checks 3 and 4) as a verdict rather than a candidate. Both checks are structurally prone to false positives — `keep` is a normal, frequent, correct answer, not a failure to clean up.
- Writing `appliesTo: []` or `relatedTerms: []` after a delete empties the list — omit the key.
- Scanning `tools/` for stale `appliesTo` — that surface has no such field.
- Listing `context/` one level deep. Its entries sit in a folder per `kind`, so a non-recursive listing collects nothing and every context-scoped check silently reports clean.
- Answering `delete` on a duplicate-slug finding without first establishing whether the two files are one entry duplicated by a missed relocation or two distinct entries that collided. Only the first has a copy that's safe to remove; the second needs a rename.
- Creating a backlink solely to make an orphan finding disappear, instead of answering `keep` when the entry is legitimately unreferenced.
- Reading, listing, or flagging anything under `credentials/` — it's out of scope for every check, not just the automatic ones.
- Editing, deleting, or flagging `vision.md` itself — it's check 7's reference, never a finding, and revising it is `/atlas-vision`'s rerun flow.
- Treating a stale-tension finding as a prompt to delete the entry. The finding is about the `tension` line; the entry it sits on is untouched unless some other check flagged it.
- Making a network request for the dead-`url` check without asking first, or running it as part of the default pass without the step 3b confirmation.
- Running unprompted, as another skill's preflight step. This is user-invoked maintenance, not something `/implement`, `/diagnose`, or any working skill fires automatically.
