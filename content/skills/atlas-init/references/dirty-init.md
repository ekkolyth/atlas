# Dirty init — scaffolding mid-conversation

The path for when there is one thing to record ([context](context.md),
[vocabulary](vocabulary.md), [tools](tools.md), or [vision](vision.md)) and no
atlas to hold it. Run the procedure below, then finish that write.

Do not send the user away to run `/atlas-init` and come back. They asked for one
thing captured. Losing it to a setup errand is how entries stop getting written
at all — the atlas ends up empty because recording anything always cost one
detour more than it was worth.

## Before the offer

Run the check in **Locate the atlas** in [SKILL.md](../SKILL.md). An old atlas
means `/atlas-migrate`, not a scaffold.

## The offer

One question, asked once:

> No atlas in this repo yet. Scaffold one so this has somewhere to live?

Yes → scaffold, then carry on with the original write.

No → drop the atlas write, complete the rest of the task normally, and **don't
ask again this session**. A second prompt for the next entry reads as nagging,
and the user already answered.

## What a dirty init does

Structure only: follow **Scaffold** in [SKILL.md](../SKILL.md), including its
credentials check. Then go straight back to the write.

## What a dirty init does NOT do

- **No seeding pass.** [The scan](scan.md) and [the interview](interview.md)
  belong to a full init. Running either here hijacks a conversation that was
  about something else — the user wanted one entry, not a survey.
- **No tracking question.** Say in the closing line whether git ignores the atlas
  and move on; keeping the atlas out of git is a decision worth making
  deliberately, not mid-task.
- **No commit.** The task's normal flow decides that.

## Closing line

After the write finishes, say in one line: the atlas was scaffolded at `$ATLAS`,
whether git ignores it (`git check-ignore -q "$ATLAS/README.md"` exits 0 when it
does), and that `/atlas-init interview` or a rescan will fill in
more than the entries they've written by hand.
