---
name: todo
description: "[atlas] use when handing agreed work back in chat as short todos, not filing them to a tracker"
disable-model-invocation: true
---

A settled design or discussion forks two ways: file it in the tracker with `ticket`, or keep it in chat as a `todo`. `todo` is the lightweight, in-chat side of that fork — it collects the same information a ticket does, emits a smaller body, and hands it back in the conversation. It writes no plan and no code, and files nothing to a tracker; its deliverable is short current-state + expected-behavior bodies in chat.

Everything a todo says comes from what was already settled — the conversation, the spec if one was produced, and the repo itself. Do not interview the user for more; the only questions this skill asks are the gates named below.

## 1. Set the anchor

The **anchor** is the work as the user settled it — retained, not improved. Identify the deliverable, what it depends on, the layers and names the user gave, and the outcome each piece must make true.

Read the code the discussion touched, far enough to state the current behaviour rather than the remembered one — a claim about what exists today is checked, not recalled. Consult the atlas per the `consult-atlas-first` rule so the todos speak the project's vocabulary and don't reopen recorded decisions.

User corrections replace earlier assumptions. Do not retain, hedge, or offer alternatives to a corrected architecture.

**Done when** every claim a todo will make about current behaviour has been checked against the code.

## 2. Write the bodies

One deliverable → one todo; a design that slices into several verticals → one todo each. No tracker, no project, no blocking relations — a todo set is a flat list in chat.

Each body follows the **Todo** contract in [the artifact contract](../investigate/references/artifacts.md). An agent picks it up cold, so it stands on its own — write it per `writing.md`, in a peer's voice, not a formal report. Two parts, nothing else:

- **Current state** — the wrong behaviour today, with the `file:line` and the offending code shown where that's clearer than describing it. Read the code in step 1 to get it right.
- **Expected Behavior** — what a build or fix must make true, as observable-outcome bullets, one line each.

A slot the design left undecided is marked undecided, never invented. The heavier detail a ticket or spec carries — verification steps, inline repo rules, scope tables, dependency edges — stays out; that's what `/ticket` is for.

**Done when** each body is **Current state** + **Expected Behavior**, stands on its own in a peer's voice, and carries nothing beyond those two parts except an undecided-slot marker.

## 3. Hand back

Print the todo set in the conversation, clearly delimited, complete enough that the user can copy it verbatim. Nothing is filed to a tracker — that is `ticket`'s job. Todos carry no AI mention and no attribution trailer.

**Done when** every todo body has been printed in chat.
