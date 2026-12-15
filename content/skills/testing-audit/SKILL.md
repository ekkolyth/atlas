---
name: testing-audit
description: "[atlas] use when auditing a repo's tests for false confidence, missing boundary coverage, brittle assertions, or wasted verification"
---

# Testing audit

Find tests and test infrastructure that provide misleading confidence or spend
effort without protecting behavior. Audit against the repository's testing
contract, not a preferred framework, coverage percentage, or test pyramid.
This is read-only: report findings and proposed directions; changing tests,
production code, configuration, or coverage gates is a separate authorized task.
No automatic cleanup, deletion, snapshot updates, or repair dispatch.

The router-resolved `verification.md` owns the testing philosophy and
`contract-first.md` owns model and boundary proof. Read those, the applicable
language/local testing rules, and the atlas's testing entry when available.
Without them, use the repo's documented conventions and the concrete failure
tests claim to prevent; mark missing standards rather than inventing policy.

## 1. Bound the audit

Honor scope supplied in the request; do not ask again. Supported scopes:

- **Full repo** — default when none is supplied; inventory every test surface.
- **Subtree `<path>`** — tests and test infrastructure under that path.
- **Since `<ref>`** — use the merge base of the supplied ref and HEAD for
  committed changes, plus relevant working-tree changes. Include tests affected
  by changed production code or configuration, not just modified test files.
  Resolve the ref explicitly; ask if missing or ambiguous rather than assuming
  `main`. Include removed tests when evaluating lost protection.
- **Infrastructure** — runner/compiler inclusion, fixtures, shared test helpers,
  scripts, and CI verification; inspect representative tests to check their use.

Discover tests through manifests, runner configuration, build tags, and scripts,
not filename extensions alone. Include type-level and contract tests. Exclude
dependencies, generated outputs, caches, and vendored suites unless requested.
Generated code may be supporting evidence; authoritative generated contracts
must not be mistaken for disposable test output. Never search credentials.

Related production code, producers/consumers, shared helpers, and configuration
outside the selected scope may be read as evidence; unrelated findings remain
out of scope. State the scope and exclusions. If a full audit cannot finish,
name the inspected subset and remaining surfaces; never call a sample complete.
No tests found is an inventory result, not a passing audit or automatic demand
to write tests everywhere.

**Done when** the target list, scope, and exclusions are explicit, or the missing
path/ref has been returned to the user.

## 2. Establish what actually runs

Read the target workspaces' test/typecheck/build scripts and their invoked
configuration. Trace relevant CI callers, include/exclude patterns, integration
tags, setup/teardown, and shared fixtures. Establish which command executes or
typechecks each claimed protection. A test runner that strips types does not
prove a type assertion ran; a file excluded by one config may run through another.

Read the subject and relevant callers alongside its tests. Establish the
observable contract and the failure scenario before judging the assertions.
Consult existing good tests as working references; absence of a precedent is
not permission to invent a testing architecture.

**Done when** each inspected surface has an identified execution path and
subject/contract, or an explicit evidence gap.

## 3. Hunt by failure mechanism

Use batched searches to find candidates, then read and confirm them. A search
hit, missing coverage number, or unfamiliar test style is never a finding.
Check each mechanism group, T1–T8, in
[`../testing/references/mechanisms.md`](../testing/references/mechanisms.md)
against the actual contract, using its **Confirm by showing** and **Don't flag
merely because** parts.

For each candidate, follow test → subject → relevant boundary/configuration.
State either a concrete wrong implementation the test would accept, a valid
refactor it would reject, or the verification it demonstrably duplicates or
never executes. Check counterevidence before retaining it. Missing evidence
stays an open question, not a confirmed defect.

Run a focused existing check only when it settles a specific uncertainty. Read
its command/setup first and honor the repo's process and environment permissions;
do not launch a whole suite, install dependencies, start services, or mutate
fixtures just to complete the audit. Reuse applicable results. Distinguish
executed reproductions, source-proven mechanisms, and untested hypotheses.
Unavailable execution limits the claim; it does not erase source evidence.

**Done when** every retained finding has test and subject/config citations, a
mechanism, counterevidence considered, and an honest verification status. Every
scoped target is inspected or explicitly marked uninspected.

## 4. Report and stop

Chat report by default; use an existing caller-supplied report path if given.
Start with scope, inspected/total targets, uninspected surfaces, and checks
actually run. Group findings by T1–T8, most consequential first. Give each a
stable ID, such as `T2-1`, with:

- Test and production/configuration `path:line` references.
- The failure mechanism and why the lost protection or extra work matters.
- Evidence status: observed, source-proven, or needs evidence. Count only the
  first two as confirmed; keep unresolved questions separate.
- A bounded fix direction and an inspected working reference, or explicitly
  `no working reference — design needed`.
- The behavior/coverage to preserve and the check that would establish the fix.

Deduplicate by mechanism while retaining all confirmed occurrences in scope.
Do not turn one example into a repo-wide count. Omit empty groups. A clean result
means no confirmed findings within the inspected scope, not that tests are
universally sound. Never recommend deleting a test solely to make the suite
smaller or green; establish what still protects its behavior.

End with unresolved evidence and the highest-value next group to address, if
any. If the user asks for fixes, carry the selected findings and verification
into the normal design/repair flow; the audit itself grants no editing authority.

**Done when** the user has an actionable, scoped report with coverage limits,
and the audited repository is unchanged.
