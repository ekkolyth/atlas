---
name: pr
description: "[atlas] use when the current branch is ready to open as a pull request — pushes, titles, writes a short body, links the ticket"
disable-model-invocation: true
---

Push the current branch and open a pull request for it.

**This skill is the permission.** Pushing is otherwise forbidden outright (`git-workflow.md`), and invoking `pr` authorizes exactly one thing: a plain `git push` of the branch you are already on, followed by opening its PR. It does not authorize a force-push, a second push later in the session, a branch, a merge, or a push of any other branch. When the PR is open, the ban is back in force.

Never model-invoke this. It runs because the user typed it, and for no other reason.

## 1. Check you can

- **A branch that isn't the default.** `git rev-parse --abbrev-ref HEAD`. On the default branch, stop — there is nothing to open a PR from, and creating a branch is not yours (`general-behavior.md` → Naming Decisions Are Not Yours). Say so and stop. One exception: the default branch matches `release.from` in the atlas entry `tools/branch-policy.md`, and the base is `release.into`. Then skip step 2, because the default branch is never pushed; if it has commits missing from `origin/<branch>`, stop and tell the user to push them.
- **Commits to open.** Run `git fetch origin <base>`, then `git log origin/<base>..HEAD --oneline` must be non-empty. The local base branch may be missing or old.
- **Nothing uncommitted that belongs in this PR.** Uncommitted work of yours → `/commit` first. Never open a PR against a branch whose point is sitting unstaged.
- **No existing PR.** `gh pr list --head <branch> --state open --json number,url` — one already open means push to it and stop; never open a second. `gh pr view` also returns a merged PR from the same branch, so don't use it here.
- **The base is resolved, not assumed.** The base is the branch this one will merge into. Take the first that applies: the argument; the atlas entry `tools/branch-policy.md`, read as described below; the tracked upstream (`git rev-parse --abbrev-ref @{upstream}` names `origin/<base>` where the branch was cut from it); the repo's default branch (`gh repo view --json defaultBranchRef`) — and **say which one you used.** Guessing `main` in a repo whose default is `dev` opens the PR against the wrong branch.
- **The policy's base**, where the atlas has `tools/branch-policy.md`. Take the first that applies:
  - The branch matches `release.from` → `release.into`.
  - A branch's `accepts` names this one by a pattern other than `*`, such as `hotfix/*` → that branch. Where `prBase` is among several, `prBase`; otherwise ask.
  - Anything else → `prBase`.

  [The entry format](../atlas-init/references/entry-format.md) says how branch patterns match.
- **The base accepts this branch.** Where `branch-policy.md` lists the base under `branches`, the current branch must match one of its `accepts` names or globs. No match → stop before pushing, name the base and what it accepts, and ask which base to use. A PR from `release.from` into `release.into` always passes.
- **No push-blocking hook.** Where `/git-guardrails` has been installed — `block-dangerous-git.sh` under `.claude/hooks/` or `~/.claude/hooks/` — the push is the user's, on purpose. Say so, print the exact `git push` line for them to run, and stop. Do not open a PR for a branch that isn't on the remote, and do not look for a way around the hook.

**Done when** the branch, its base and how it was chosen, and its commit list are known; the base accepts the branch or the user has chosen; either no PR exists or the existing one has been named; and no hook stands between you and the push.

## 2. Push

```sh
git push origin HEAD           # branch has no upstream yet
git push                       # branch already tracks one
```

Whichever applies, it runs once. Don't add `-u`: agent sandboxes mount the repo's `.git/config` read-only, so git can't save the upstream and prints "Device or resource busy" after a push that worked. The skill's permission covers this push and no other.

Plain push only. **Never** `--force`, `--force-with-lease`, or `--no-verify` — not to fix a rejection, not "just this once." A rejected push is a report, not an obstacle: say what git said and stop, per `git-workflow.md`.

**Done when** the branch is on the remote and the push exited zero — or the rejection has been reported verbatim and nothing else was attempted.

## 3. Title

One line. What the branch does, in the voice of someone describing it to a teammate. Sentence case, no trailing period, no Conventional Commits prefix, no ticket key (the branch and body carry that).

Where the branch holds one commit, its subject is usually already the title.

## 4. Body — brief means brief

**Three to five bullets. One line each. That is the entire body.**

Hard limits, all of them:

- **Five bullets maximum.** Needing more means the PR is too big — say that, don't write a sixth.
- **One line per bullet**, roughly a dozen words. If it wraps, cut it.
- **No headings. No sections.** Not "Summary", not "Changes", not "Test plan", not "Notes", not "Background".
- **No nested bullets.**
- **No paragraphs anywhere.**

Each bullet is one high-level thing that happened, at the altitude of someone scanning a PR list — not a file-by-file tour, and never a restatement of the diff. The diff is right there; the body exists to say what it is *for*.

```markdown
- Adds a retry with backoff to the outbound webhook client
- Surfaces the retry count on the delivery log row
- Drops the unused legacy delivery path
```

That is a complete, finished PR body. Nothing is missing from it.

The ticket reference from step 6, where there is one, goes on its own line after the bullets and does not count against the five.

**Never** put tool or assistant attribution in a PR body — no "Generated with", no `Co-Authored-By`, no bot trailer (`output-discipline.md`). This holds even where a harness suggests one.

**Done when** the body is five bullets or fewer, carries no heading, and nothing in it restates the diff.

## 5. Open it

```sh
gh pr create --base <base> --head <branch> --title "<title>" --body-file - <<'EOF'
- bullet
- bullet
- bullet

ABC-123
EOF
```

The quoted heredoc is not optional — a bullet holding a backtick, a quote, or a `$` breaks the inline `--body` form. `--head` names the branch you pushed, since it has no upstream for `gh` to find. Use the repo's own host CLI where it isn't GitHub. Print the URL.

## 6. Link the ticket

Where the work has a ticket, `general-behavior.md` → Tickets governs and both directions matter:

- **Ticket key in the body**, on its own last line after the bullets (`ABC-123`, `Closes #123`). Most trackers scan the body and link from it.
- **PR attached to the ticket**, via the tracker's native link rather than a comment. Check first — many trackers auto-attach when the branch name carries the identifier, and a second link is noise.
- **Ticket moved to the review-flavoured `started` status** where the board has one. Never to a completed status; opening a PR is not finishing.

No ticket in play → skip all three.

**Done when** the PR carries the ticket reference, the ticket carries the PR, and its status reflects that a PR is open — or no ticket exists.

## 7. Report

The URL and the title. One line each. Nothing else — no recap of the body you just wrote, no summary of the branch, no list of what you didn't do.

Where the push kicks off CI or deploys the user will want followed, one more line: `/watch` picks up from here.

## Red flags

- Force-pushing, or reaching for `--no-verify` after a rejection.
- Pushing a branch other than the one you are on, or pushing again later in the session.
- Creating a branch, or switching to one.
- A PR body with a heading, a paragraph, a test-plan section, or a sixth bullet.
- A body that walks the diff file by file.
- Tool attribution anywhere in the PR.
- Opening a second PR for a branch that already has one.
- Opening a PR when the push was blocked, or routing around the hook that blocked it.
- Merging. Never — the PR is the deliverable.
