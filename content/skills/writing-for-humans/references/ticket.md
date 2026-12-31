# Ticket

Whoever picks a ticket up has no access to the conversation that produced it, so it has to stand on its own. Write it per `writing.md`, in a peer's voice, not a formal report: short, direct, only what changes what the assignee does.

## Title

The problem or the outcome, in words someone who has never opened the code understands. "Saved searches can hang when the database is slow", not "Send every search query through the shared client".

## Altitude

Write each ticket at the **altitude** of a mid-sized implementation slice:

- Name logical pieces, component categories, package boundaries, and important examples.
- Include folder or package names when they clarify ownership, and component names when the user gave them or they define the architecture.
- Do not descend into props, callbacks, algorithms, file-by-file edits, or implementation order.
- Do not float above the work with generic objectives ("build a native experience") when the design names concrete layers.

An engineer can understand each slice and its boundaries without receiving an implementation plan.

## Opening

Two to four plain sentences under a `## Problem` heading, before anything else. Say what goes wrong today, who it affects, and what should be true instead. File paths, symbol names, line numbers, and counts go below the opening. For a cleanup with no visible symptom, say that nothing is broken for users and name what it costs the people changing the code. For something new, say what people can't do today and who needs it. A parent ticket opens the same way, with its overview below. State an effect you inferred from the code as inferred.

## Below the opening

The sections that apply:

- Evidence for the current state, cited from the code. Include the paths, counts, and types the assignee needs to find the work, and leave out the rest. Show the offending lines where that's faster than describing them.
- For a bug, how to reproduce it, or where it was seen when nobody has reproduced it.
- What a build or fix has to make true, as observable outcomes.
- Verification, and any repo rule that binds the work, stated inline so the reader needn't already know which rules exist.
- Dependencies on and from the other tickets in the set.
- A slot the design left undecided is marked undecided, never filled with invented content.

## Check

The user could read only the title and opening and say what is wrong and why it matters. The body carries the sections that apply with nothing padded to fill space, and holds no placeholder except slots the design left open.
