# Dirty init — scaffolding mid-conversation

The path for when a *writing* skill (`/atlas-update`, `/atlas-modeling`,
`/atlas-tools`) has an entry to record and finds no atlas. Those skills don't
scaffold on their own; they run the procedure below, then finish their own write.

Do not send the user away to run `/atlas-init` and come back. They asked for one
thing captured. Losing it to a setup errand is how entries stop getting written
at all — the atlas ends up empty because recording anything always cost one
detour more than it was worth.

## The offer

One question, asked once:

> No atlas in this repo yet. Scaffold one so this has somewhere to live?

Yes → scaffold, then carry on with the original write.

No → drop the atlas write, complete the rest of the task normally, and **don't
ask again this session**. A second prompt for the next entry reads as nagging,
and the user already answered.

## What a dirty init does

Structure only:

1. `mkdir -p "$ATLAS/context" "$ATLAS/vocabulary" "$ATLAS/tools"` at the
   **default** path, `$REPO_ROOT/.agents/atlas`.
2. Copy [README-TEMPLATE.md](../README-TEMPLATE.md) to `$ATLAS/README.md`,
   byte-for-byte.

That's all. Then hand control straight back to the calling skill.

## What a dirty init does NOT do

- **No seeding pass.** The codebase read and the candidate interview in `SKILL.md` are a
  full-init concern. Running them here hijacks a conversation that was about
  something else — the user wanted one entry, not a survey.
- **No tracking question.** Default is untracked, same as a full init that was
  answered "no". Mention it once in the closing line and move on; the carve-out
  is a decision worth making deliberately, not mid-task.
- **No seeding pass.** A bare scaffold holds no entries.
- **No commit.** The calling skill's normal flow decides that.

## Closing line

After the calling skill finishes its write, say in one line: the atlas was
scaffolded at `$ATLAS`, it's gitignored by default, and `/atlas-init` will do a
seeded pass over the codebase when they want more than the entries they've
written by hand.
