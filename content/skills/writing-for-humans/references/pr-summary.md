# PR summary

## A pull request

### Title

One line. What the branch does, in the voice of someone describing it to a teammate. Sentence case, no trailing period, no Conventional Commits prefix, no ticket key (the branch and body carry that).

Where the branch holds one commit, its subject is usually already the title.

### Body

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

A ticket reference, where there is one, goes on its own line after the bullets and does not count against the five.

**Never** put tool or assistant attribution in a PR body — no "Generated with", no `Co-Authored-By`, no bot trailer (`output-discipline.md`). This holds even where a harness suggests one.

## A release pull request

A release pull request collects several merged pull requests, so its body is longer than five bullets and has headings.

### Title

`[Release] <title>`. The title names the one to three changes a user of the product would notice, in sentence case.

### Body

In this order:

```markdown
<the release notes>

## Included pull requests

- #<n> <child PR title> (<ticket key, where the child PR or its branch names one>)

## Before merging

- <an action a human must take before the merge, and what fails if it is skipped>
```

Write the release notes per [the release notes reference](release-notes.md), from the diff and the child PR bodies. A listed `#<n>` links the child PR. A bare ticket key lets the tracker link itself.

Omit `## Before merging` by default. Append it only when at least one action meets all three conditions:

- A human must perform it.
- It must happen before the merge.
- Skipping it causes a specific, identifiable failure.

Exclude merge-method reminders, work CI handles, information already visible on the PR, local environment limitations, routine QA reminders and generic verification gaps.

Write one bullet per qualifying action. State what to do and what will fail if skipped. For example:

- Add the new callback URL to the production OAuth allowlist. Otherwise users will be unable to sign in after deployment.

No tool or assistant attribution (`output-discipline.md`).
