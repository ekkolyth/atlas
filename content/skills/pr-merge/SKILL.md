---
name: pr-merge
description: "[atlas] use when several open PRs should be merged onto one staging branch, checked and reviewed together, and opened as one release PR"
disable-model-invocation: true
---

Collect the open pull requests, merge them onto one **staging branch**, check and review the combined result, repair what the checks and the review find, and open one **release PR** that carries them all. Merging that one PR lands every **child PR** and runs the pipelines once.

**This skill is the permission**, and it is narrow. Pushing is otherwise forbidden (`git-workflow.md`). Invoking `pr-merge` authorizes one plain `git push` of the staging branch, in step 7, to open or update its release PR. The default branch stays the user's: this skill never pushes to it and never merges the release PR.

Never model-invoke this. It runs because the user typed it.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

## 1. Collect the child PRs

Resolve two branches first. The **PR base** is the branch the child PRs target. The **base** is the branch the release PR merges into. They are often the same branch.

- **The atlas has `tools/branch-policy.md`**, and the user named no base or named `release.into` → the PR base is `prBase`, and the base is `release.into`. With no `release` section, `prBase` is both.
- **The user named any other base** → it is both.
- **Neither** → the default branch is both.

The policy's `release` section applies only when the base is `release.into`. For any other base, use that branch's own `method` and `accepts`. [The entry format](../atlas-init/references/entry-format.md) says how branch patterns match.

The release PR has to land with a merge commit, or the child PRs' own commits never reach the base and the host can't mark them merged. When the policy's method for it (`release.method` where the section applies, otherwise the base's `method`) is `squash` or `rebase`, stop before merging anything, say so, and ask how to proceed.

```sh
gh repo view --json defaultBranchRef --jq .defaultBranchRef.name
gh pr list --state open --limit 100 \
    --json number,title,headRefName,baseRefName,isDraft,mergeable,statusCheckRollup,body
git fetch origin <base> <pr-base> '+refs/pull/*/head:refs/remotes/pr/*'
```

A **child PR** is an open, non-draft PR against the PR base, minus any the user excluded. Drafts and PRs against another branch are skipped. Record them internally.

Record each child PR's head SHA and which of its own checks are failing. Step 4 uses the failing checks to tell a failure a child PR brought with it from one the combination caused.

**Done when** the base and the PR base are named with how they were chosen, the policy's method allows a merge commit or the user has decided, every child PR is listed with its head SHA, and every skipped PR is listed with the reason.

## 2. Settle the staging branch

- **On the base** → stop and ask which branch to use. Where the `release` section applies, offer `release.from` itself, or a name that matches it when it is a glob. Otherwise offer the name the repo's history already uses for this (`git log --merges --oneline -30` shows earlier staging merges), per the repo's atlas entry `tools/branch-naming.md`. Naming and creating a branch is the user's call (`general-behavior.md` → Naming Decisions Are Not Yours).
- **On any other branch** → that branch is the staging branch, once it passes the checks below. Uncommitted work of yours → `/commit` first.

Check the staging branch, against the policy where there is one:

- **The `release` section applies and the branch doesn't match `release.from`** → stop and ask which branch to use, naming what `release.from` allows. If the user keeps this branch, the release PR falls outside the `release` section, so run step 1's method check again with the base's own `method`.
- **The section doesn't apply and the branch doesn't match the base's `accepts`** → stop and ask which branch to use, naming what the base accepts.
- **The branch is the repo's default branch** → stop, because this skill never pushes to it. Where it matches `release.from`, say that `/pr` opens its release PR.
- **The branch is the PR base** (a permanent staging branch) → pushing it merges every child PR at once, before the release PR lands, and puts step 6's repair commits straight on it. List the child PRs, say that they will land on it with merge commits and that the repairs will land with no PR of their own, name its recorded `method` when that differs, and ask. On no, stop: the user merges the PRs they want and runs this again. With no child PRs open, ask about the repair commits alone, then skip step 3.

The staging branch must contain the fetched base: `git merge-base --is-ancestor origin/<base> HEAD`. Behind it → `git merge origin/<base>` before step 3. Where the PR base is a different branch, the same holds for `origin/<pr-base>`.

**Done when** you are on the staging branch, it contains `origin/<base>` and `origin/<pr-base>`, the tree is clean, and, where the branch is the PR base, the user has agreed to the child PRs and the repair commits landing on it.

## 3. Merge each child PR

One merge commit per child PR, lowest number first:

```sh
git merge --no-ff --no-edit -m "merge PR #<n> into <staging>" pr/<n>
```

`--no-ff` is the point of the whole skill: the child PR's own commits stay in history, so the host marks it merged when the release PR lands. Never squash or rebase a child PR onto the staging branch.

A conflict → load `resolve-conflicts`, read both PRs' changes to the file, and keep what each intended. Record the file and what you kept; step 5 hands every resolved conflict to the review. A conflict where the two PRs want different behaviour is a decision: stop and ask, with the options.

**Done when** `git merge-base --is-ancestor pr/<n> HEAD` succeeds for every child PR, and each resolved conflict is recorded with its file and resolution.

## 4. Run the checks

Read how this repo tests and builds from the atlas `tools/testing.md` entry and the local rules; ask once if neither says. Run every test surface, the typecheck, and the build on the staging branch. `general-behavior.md` → Running the app and its services still binds: a surface that needs a container or a running server runs through the dev-stack commands. With no mapping, record it internally as not run and never start it another way.

Sort each failure before touching it:

- **From the base** — the same check fails on `origin/<base>` or `origin/<pr-base>` with no child PR involved.
- **From one child PR** — that PR's own checks fail the same way (step 1), or the failing code is only in its diff.
- **From the combination** — it passes on every child PR alone and fails here.
- **From the environment** — a missing tool, secret, or service on this machine. Record it internally as an environment limitation, not a defect.

A test that fails in the full suite and passes alone is still a failure. Capture the output of a failing full run before reasoning about it.

**Done when** every surface is recorded as passed, failed with its source, or not run with the exact reason.

## 5. Review once

Invoke `pr-review` on the staging branch against the base. Give it the conflict resolutions from step 3 and the known failures from step 4, so its hunters check the first and skip the second. One review for the whole branch; its report directory is where step 6 reads from.

**Done when** the review's report exists with a verdict on every Critical and Important finding.

## 6. Repair

Work through the step-4 failures and the review's ranked findings, Minor and Nit included, most severe first. Leave out the findings the review refuted and its "Pre-existing, not caused by this change" list:

- **Cause already stated** — a review fix prompt, or a failure whose mechanism step 4 named → `repair`.
- **Symptom only** → `diagnose` first, then `repair` with its plan.
- **Needs a decision** — a finding the review marked as a design or naming choice, or a fix that would change what a child PR set out to do → ask the user, one question at a time. Carry on with the repairs that do not depend on the answer.
- **Unresolved evidence** — a Critical or Important finding marked `NEEDS_EVIDENCE` → settle it as `pr-review` step 6 says, and ask the user about any that remain before step 7.
- **Not verified** — a Minor or Nit finding the review marked `not verified` → read the code it names first. The claim holds → take the route above that fits, **Needs a decision** before the others; a fix that goes beyond what the child PRs set out to do needs a decision too. The claim does not hold → record the code that contradicts it for step 9.

Only a decision in the [plan, as `pr-feedback` defines it](../pr-feedback/SKILL.md#3-judge-each-finding-against-the-plan), leaves a finding that holds unfixed.

Each repair is its own commit on the staging branch through `/commit`. Rerun the surfaces a repair touches, then every surface once at the end.

**Done when** every surface from step 4 passes or is recorded as not run, every confirmed finding and every `not verified` finding whose claim holds is fixed, or left open by the user's decision and recorded internally with that decision, every other `not verified` finding is recorded with the code that contradicts it, and no Critical or Important finding is still `NEEDS_EVIDENCE` without the user's decision.

## 7. Bring the staging branch up to date, then push

Child PRs move while this runs. Repeat step 1's fetch and compare:

- **A child PR has new commits** → merge its head again (`merge PR #<n> update into <staging>`) and rerun the surfaces its diff touches.
- **A new PR opened** → merge it under step 3. Where the staging branch is the PR base, ask first, as in step 2.
- **The base or the PR base moved** → `git merge origin/<base>` or `git merge origin/<pr-base>`.

Record internally which commits merged here missed step 5's review.

Then one plain push of the staging branch:

```sh
git push origin HEAD
```

Never `--force`, `--force-with-lease`, or `--no-verify`, and never a refspec that names the base. A rejected push is a report: quote what git said and stop. Where `/git-guardrails` has installed `block-dangerous-git.sh` under `.claude/hooks/` or `~/.claude/hooks/`, the push is the user's: print the line for them and stop until they have run it.

**Done when** every open child PR's head is an ancestor of `HEAD` and `git ls-remote origin refs/heads/<staging>` prints the SHA of `HEAD`.

## 8. Open the release PR

`gh pr list --head <staging> --base <base> --state open --json number,url` first: a release PR already open for this branch gets its title and body updated with `gh pr edit <n> --title "$title" --body-file -`, built the same way as the create command below, never a second PR. Don't use `gh pr view` for this, because it also returns a merged PR from the same branch.

**Title:** `[Release] <title>`. The title names the one to three changes a user of the product would notice, in sentence case.

**Body**, in this order:

```markdown
<two or three sentences: what this release changes for the people using it>

## Changes

- <one line per change, grouped by area when there are more than six>

## Included pull requests

- #<n> <child PR title> (<ticket key, where the child PR or its branch names one>)
```

Where the PR base differs from the base, the release also carries PRs merged into the PR base earlier. List those under `## Included pull requests` too:

```sh
gh pr list --state merged --base <pr-base> --limit 100 --json number,title,mergeCommit
```

A PR belongs in the list when its `mergeCommit.oid` is an ancestor of `HEAD` and not of `origin/<base>`, and it isn't already listed as a child PR. The list is ordered by when each PR was opened, so when it comes back with as many PRs as the limit, raise the limit and run it again.

Omit `## Before merging` by default. Append it only when at least one action meets all three conditions:

- A human must perform it.
- It must happen before the merge.
- Skipping it causes a specific, identifiable failure.

Exclude merge-method reminders, work CI handles, information already visible on the PR, local environment limitations, routine QA reminders and generic verification gaps.

Write one bullet per qualifying action. State what to do and what will fail if skipped. For example:

- Add the new callback URL to the production OAuth allowlist. Otherwise users will be unable to sign in after deployment.

Write the summary from the diff and the child PR bodies. A listed `#<n>` links the child PR. A bare ticket key lets the tracker link itself; `general-behavior.md` → Tickets governs, and the child PRs already own their tickets' status, so change none here. No tool or assistant attribution (`output-discipline.md`).

```sh
title=$(cat <<'EOF'
[Release] <title>
EOF
)
gh pr create --base <base> --head <staging> --title "$title" --body-file - <<'EOF'
…
EOF
```

**Done when** one release PR is open against the base and its body lists every child PR merged into the staging branch and every earlier PR the release carries. Check that `## Before merging` lists all and only qualifying actions with their consequences. If none qualify, omit the entire section or remove it when updating an existing PR.

## 9. Report

Give the release PR's URL and title. If step 8 included `## Before merging`, repeat only its action and consequence bullets. Then name, one line each, every check that did not run, with the reason, every commit merged after step 5's review, and every `not verified` finding step 6 found incorrect, with the code that contradicts it. Where the PR base differs from the base and the staging branch is not the PR base, add one line: once the release PR lands, the base has to be merged into the PR base with a merge commit, because until then the child PRs stay open and the PR base lacks this release's repairs. With none of these, stop after the title.

## Red flags

- Pushing to the base, merging the release PR, or closing a child PR by hand.
- Squashing or rebasing a child PR onto the staging branch.
- Opening the release PR while a child PR's newest head is missing from the staging branch.
- Calling a surface passed when it was not run.
- Fixing a review finding that changes what a child PR set out to do, without asking.
- A second `pr-review` run after repairs, or a second release PR for the same branch.
