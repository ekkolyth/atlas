---
description: "Git workflow — never push, no force, no worktrees, no reset hacks."
alwaysApply: true
---

# Git workflow

Operational git rules. Apply to every repo. Commit only through the `commit` skill, which owns the message format.

## Commit as you go

Asking for a change is the order to commit it. When a requested change is
done and the project's checks pass on the files you touched, commit it through
`/commit` before moving on. Don't ask first, and don't hold finished work
uncommitted for the end of the session. This overrides a harness default of
"commit only when asked". Push stays forbidden.

Don't commit:

- work the user hasn't approved yet: a draft shown for review, or an edit
  made while helping them decide;
- when the user has said not to commit, until they say otherwise.

One commit per finished change, not per file and not one for the whole session.

## Never push

Do not run `git push` under any circumstances. The user pushes manually. No exceptions for "the branch is clean," "the PR is ready," or "the test passed."

**Four carve-outs, all narrow.**

- **`/pr`** — pushes the branch you are already on, once, to open its pull request. That is the skill's whole purpose and the user typed it. It never creates or switches a branch, never pushes a second time, and never merges.
- **`/watch`** — pushes at the one step of its own subagent's fix-and-rebuild loop that commits a fix that subagent both applied and verified locally, on the current branch.
- **`/pr-feedback`** — pushes the branch you are already on, once, after committing the review fixes it verified locally and its fixes for failing CI checks. A CI-check fix may be pushed unverified only when its check can't run on this machine. It never creates or switches a branch, never pushes a second time, and never merges.
- **`/pr-merge`** — pushes the staging branch you are already on, once, to open or update its release pull request. Where that branch is a permanent staging branch, the push also lands the child pull requests and the repair commits on it, so the skill asks the user first. It never pushes to the default branch, never pushes a second time, and never merges the release pull request.

All four are plain `git push` only: never `--force`, never `--force-with-lease`, never `--no-verify`. Every other context — any other skill, any orchestrator, any subagent — remains bound by "never push", and the carve-out ends when the authorized action does. Do not extend any of them by analogy.

## Branch policy

The atlas entry `tools/branch-policy.md` says which branch a PR targets, which
branches each long-lived branch accepts, and the merge method for each. Read it
before you choose a PR base or advise on a merge. When the user orders a merge,
use the method it records. A PR from `release.from` into `release.into` uses
`release.method`, not the branch's own method. The entry grants no permission to
push or merge.

## No force-push

Never propose force-push to resolve a non-fast-forward error. Use a merge-based reconcile instead:

```sh
git fetch origin
git merge origin/<branch>         # standard merge
git merge -s ours origin/<branch> # when local should win and history must remain linear
```

`--force-with-lease` is also off-limits unless the user explicitly asks for it on a branch only they own.

## No worktrees

Don't create `git worktree add` setups unless explicitly asked. Work on the current branch. If isolation is needed, ask first.

When a worktree is created, it goes in a `.worktrees/` folder at the repo root, and `.worktrees/` must be gitignored. Never put one in a folder next to the repo, such as `../<repo>-feature` or `../worktrees/<branch>`. If `.worktrees/` isn't in `.gitignore` yet, add it before creating the worktree.

```sh
git worktree add .worktrees/<branch> <branch>
```

## No destructive shortcuts

`git reset --hard`, `git checkout .`, `git restore .`, `git clean -fd`, `git branch -D` — never used to "get around" an obstacle. Investigate the obstacle first.

## Hooks

Never bypass pre-commit / commit-msg hooks with `--no-verify`, `--no-gpg-sign`, `-c commit.gpgsign=false`. This holds even when signing hangs, times out, or the signer errors — a stuck signer is a blocker to report, not an obstacle to route around. Don't retry into a bypass flag on the same command; a failure means stop.

When `git commit` fails or hangs on signing: stop, show the exact error, and ask the user how to proceed. Do not silently fall back to an unsigned commit, do not choose a "just this once" flag on the user's behalf — that's the same unilateral-decision violation as picking a name or a design without asking. If a signed commit already landed unsigned before this was caught, say so immediately and offer `git commit --amend -S` once signing works — don't leave it in history quietly.

## CI / workflows

When touching `.github/workflows/`, don't leave a file with mixed or deprecated action references. Match the repo's pinning convention rather than imposing one:

- **Pinned to a commit SHA** — leave it pinned. That is a supply-chain control (GitHub hardening guidance and OpenSSF Scorecard both require it), not staleness. Rewriting `@a1b2c3d…` to `@v5` is a security regression that will fail a policy gate.
- **Moving major tags** — keep the majors consistent across the file, and bump a deprecated one.

A version bump your change doesn't require belongs in its own PR — a major bump is a breaking change unrelated to the work, which `general-behavior`'s scope section forbids.
