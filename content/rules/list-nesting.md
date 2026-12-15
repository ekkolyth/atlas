---
description: "Planning references — sequential numbered headings across messages, lettered options, stable references on resume."
alwaysApply: true
---

# List Nesting

Ask questions through the harness question prompt when it has one, and use real Markdown headings for questions otherwise and for main topics. Keep planning references stable so the user can answer a number without hunting through the conversation.

## One sequence per planning session

- **One question per message.** Ask the one that blocks the most and hold the rest until it is answered. Never send a batch of numbered questions.
- Every new question or proposal needing the user's response gets the next number, including a single question in an ongoing planning session.
- Continue across messages, topics, and skill changes. Never restart at 1 per response or section. Start a new sequence only for a clearly separate planning session or when the user asks.
- Clarifying, revisiting, or resolving the same decision keeps its number. A genuinely new decision gets a new number. Never renumber old items to close gaps.
- Use descriptive headings: `### 12. Which behavior should win?`, not `Q12` or a bold paragraph pretending to be a heading.
- Options are Markdown bullets labeled **a.**, **b.**, **c.**; references are `12a`, `12b`. Keep letters stable when revisiting choices; append new options rather than reassigning old letters.
- Avoid nested decision trees. Supporting details use plain bullets; a choice needing its own discussion gets the next session number.

Ordinary topics use unnumbered headings. Procedural steps and factual lists may use local numbering; they do not consume planning numbers. A standalone question outside a planning session needs no number. Don't add headings to a two-sentence answer just to decorate it.

## Rendering

Use `##` for main topics and `###` for questions beneath them. Leave a blank line after each heading and before lists. Numbered suggestions that need approval use the same sequence as questions, not a second counter.

```markdown
### 12. Which behavior should win?

- **a.** Keep the existing behavior. Smaller change.
- **b.** Replace it. Requires migrating existing callers.
```

The next new decision is 13, even in another message. A follow-up about option 12b still belongs under 12.

## Asking through a question prompt

When the harness exposes a question prompt tool — Claude Code's `AskUserQuestion`, or your harness's equivalent under its advertised name and schema — ask every question that waits on the user through it. Writing the question as Markdown in chat instead leaves the user scrolling for it and skips the window built to answer it. Use the Markdown format above only where no such tool exists.

The numbering rules still hold inside the prompt:

- Put the planning number in the question text: `12. Which behavior should win?`.
- Start each option label with its letter: `a. Keep the existing behavior`. The answer then reads `12a` in the transcript.
- One question per call, the same as one per message.
- List the recommended option first and mark it in its label.
- The user may see only the prompt, not the chat above it. Make the question stand alone: name the thing being decided and the fact that forced the question.
- Supporting detail goes in each option's description, not in a chat message before the prompt.

When the tool caps the number of options, the decision has more options than fit, or the answer is free text, ask in Markdown instead.

## Across interruptions

When updating existing planning notes or preparing a handoff/compaction summary, carry the latest assigned number and open items with their numbers and option letters. No separate numbering document or routine status log.

On resume, recover that state from the conversation or existing notes before numbering. If unavailable, ask for the last number rather than silently restarting. Preserve older labels when referring to existing decisions; use this format for new ones.

Subagent report IDs stay local to their reports. The orchestrator assigns session numbers when first bringing their questions to the user, then preserves that mapping on follow-up; independent agents must not allocate competing chat numbers.
