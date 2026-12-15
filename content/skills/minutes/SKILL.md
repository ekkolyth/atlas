---
name: minutes
description: "[atlas] use when the user pastes a meeting transcript and wants decisions, actions, and risks written up"
web: true
---

# Minutes

Turn a pasted meeting transcript into a clean markdown record, returned in the reply. Lose no substance; drop small talk. Decisions and action items scannable at top; full discussion, contention, and risks below.

The record is history — the meeting already happened. Action items are the only part anyone is meant to act on; every other section is a plain account of what was said.

## Grounded

Every line traces to something in the transcript. You capture, you don't author. If it doesn't state a date, an owner, a due date, a decision's rationale — mark it `[unstated]`. Never infer an owner from who talked most, never soften a disagreement into a decision, never invent a due date.

Ambiguity is a finding, not a question. Something unclear in the transcript belongs in Open Questions — it is never asked back to the user, because the answer isn't in the room any more.

## Steps

**1. Intake.**
Read the transcript and take the header fields from it: title, date, attendees, organizer, goal. Whatever it doesn't state is `[unstated]`.

**Done when** every field the transcript states is captured, every field it doesn't is `[unstated]`, and nothing has been asked back to the user.

**2. Segment.**
Name every participant who spoke; split the discussion into topics.

**Done when** every substantive passage belongs to exactly one topic.

**3. Extract — apply `grounded`.**
Per topic, pull: decisions (+ who + rationale), action items (desc · owner · due · acceptance), open questions, points of contention (mark inline `⚠ contested:`), risks. Drop small talk. Every decision carries who + rationale-or-`[unstated]`; every action item carries owner + due-or-`[unstated]`; every point of contention appears both inline and in the aggregate section.

**Done when** every topic has been mined for all five, and every ambiguity has landed in Open Questions rather than being asked about.

**4. Render.**
Emit the record as standard markdown that survives being pasted anywhere, in exactly the schema that follows.

**Done when** the record matches the schema and the only checkboxes in it are the action items.

The schema is here:

[`REFERENCE.md`](REFERENCE.md)
