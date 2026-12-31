---
name: ticket
description: "[atlas] use when the user asks to ticket or file work — a design, review findings, a bug — or to rewrite an existing ticket"
---

A design or a spec forks two ways: continue here, into `blueprint` then `implement`, or leave it for the tracker. `ticket` is the **not now** side of that fork. It writes no plan and no code; its deliverable is tickets in the tracker, not prose in chat.

Everything the tickets say comes from what was already settled before the fork — the conversation, the spec if one was produced, and the repo itself. Do not interview the user for more; the only questions this skill asks are the gates named below.

**Rewriting a ticket that already exists** needs the user to have asked for that ticket to be rewritten; the request is the confirmation. If you only think a ticket is unclear, say so and leave its title and description alone. For a requested rewrite:

- Resolve the tracker as step 5 describes, then read the ticket and its comments. If you can't read it, name the blocker and stop.
- Check its claims against the code as step 1 describes, skip step 2 except its title rule, and write the title and body per steps 3 and 4.
- Keep every decision and open question the ticket records, and all the evidence the code can't give back: reproduction steps, logs, reports, and attachments.
- Update that ticket's title and description in step 5 and create nothing. Leave its status, labels, relations, and links as they are.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

## 1. Set the anchor

The **anchor** is the design as the user settled it — retained, not improved. Identify:

- The deliverable and its owner.
- Shared packages, services, or contracts it depends on.
- The layers, boundaries, and names the user gave or approved.
- The outcome each piece must make true.

For a bug or a review finding, the anchor is the reported behaviour and the code it points to. A fix someone suggested but the user hasn't agreed to is not part of it: the ticket carries that fix marked undecided.

Read the code the discussion touched, far enough to state the current behaviour rather than the remembered one — a claim about what exists today is checked, not recalled. Consult the atlas per the `consult-atlas-first` rule so the tickets speak the project's vocabulary and don't reopen recorded decisions.

User corrections replace earlier assumptions. Do not retain, hedge, or offer alternatives to a corrected architecture, and never swap a named repository shape for a cleaner-but-different abstraction.

**Done when** every named architectural concern or reported behaviour has a place in the anchor, and every claim the tickets will make about current behaviour has been checked against the code.

## 2. Size the work

Sizing comes from the work's own structure, not from ambition in either direction.

- **One deliverable, one owner** → one ticket.
- **Several verticals** → a **parent ticket** with one sub-ticket per vertical. A vertical is a piece that is independently ownable, separately verifiable, and carries its own blast radius — a different package, service, or deploy surface is the usual tell. The dependency edges between verticals become real blocking relations between the sub-tickets; the parent's description carries the overview.
- **Several pieces with no shared design**, such as unrelated bugs or review findings → **independent tickets**, one each, with no parent and no blocking relations.

Never inflate one requested ticket into a roadmap, and never cram a multi-vertical design into one ticket. Downstream work that merely *consumes* a vertical but isn't part of the design is named in the parent's description as out of scope — it does not get a ticket.

**Title:** the problem or the outcome, in words someone who has never opened the code understands. "Saved searches can hang when the database is slow", not "Send every search query through the shared client".

Present the proposed split — titles, one-line scopes, dependency edges — and get the user's confirmation. This is the one gate before publishing, so say in the same message that confirming the split also files the tickets in the tracker. When the user has named what to file, such as "ticket finding 3" or "ticket 1-8", and the result has no parent and no dependency edge, that request is the confirmation. Naming items doesn't confirm a parent or a dependency edge, so present the split when there is either.

**Done when** the user has confirmed the set of tickets and any dependency edges, or named what to file and the result has neither a parent nor an edge.

## 3. Choose the altitude

Write each ticket at the **altitude** of a mid-sized implementation slice:

- Name logical pieces, component categories, package boundaries, and important examples.
- Include folder or package names when they clarify ownership, and component names when the user gave them or they define the architecture.
- Do not descend into props, callbacks, algorithms, file-by-file edits, or implementation order.
- Do not float above the work with generic objectives ("build a native experience") when the design names concrete layers.

**Done when** an engineer can understand each slice and its boundaries without receiving an implementation plan.

## 4. Write the bodies

Each body follows the **Ticket** contract in [the artifact contract](../investigate/references/artifacts.md). An agent picks it up cold — no access to this conversation — so it has to stand on its own. Write it per `writing.md`, in a peer's voice, not a formal report: short, direct, only what changes what the assignee does.

**Title:** follows the rule in step 2.

**Opening:** two to four plain sentences under a `## Problem` heading, before anything else. Say what goes wrong today, who it affects, and what should be true instead. File paths, symbol names, line numbers, and counts go below the opening. For a cleanup with no visible symptom, say that nothing is broken for users and name what it costs the people changing the code. For something new, say what people can't do today and who needs it. A parent ticket opens the same way, with its overview below. State an effect you inferred from the code as inferred.

Below the opening, the sections that apply:

- Evidence for the current state, cited from the code read in step 1. Include the paths, counts, and types the assignee needs to find the work, and leave out the rest. Show the offending lines where that's faster than describing them.
- For a bug, how to reproduce it, or where it was seen when nobody has reproduced it.
- What a build or fix has to make true, as observable outcomes.
- Verification, and any repo rule that binds the work, stated inline so the reader needn't already know which rules exist.
- Dependencies on and from the other tickets in the set.
- A slot the design left undecided is marked undecided, never filled with invented content.

**Done when** the user could read only the title and opening of each ticket and say what is wrong and why it matters, and each body stands on its own in a peer's voice, carries the sections that apply with nothing padded to fill space, and holds no placeholder except slots the design left open.

## 5. Publish

Resolve the tracker from the atlas: `tools/issue-tracker.md` at `.atlas/`. Its frontmatter names the approved tracker and, under `project`, the project to file under; its body says how to call the tracker for each operation below. Confirm the project exists. If the entry is missing, has no calling notes, or the project isn't found, ask which tracker and project the work belongs to and offer to write the entry — don't guess, and don't fall back silently.

For new tickets, read the existing labels first and apply the ones that fit — creating a label is a user choice, not a default. Then:

- **Parent shape:** create the parent ticket; its description is the opening from step 4, then the overview — what the work is, the dependency graph, out-of-scope consumers, and any open content decisions. Create one sub-ticket per vertical under the parent, with the confirmed titles and bodies. Add each confirmed dependency edge as a blocking relation from the blocking ticket.
- **Single shape:** create the one ticket.
- **Independent shape:** create each ticket, with no parent and no blocking relations.
- **Rewrite:** update the existing ticket's title and description.

Leave `status` unset on new tickets so they land in the project's default status. Tickets carry no AI mention and no attribution trailer. Print the key of every ticket created or rewritten.

If the tracker's tools are unavailable — not connected or not authenticated in this environment — hand the finished bodies back in chat, say exactly what was missing, and stop. Check this before creating the first ticket: an unpublished set is better than a parent with sub-tickets missing.

If the tracker fails partway through a set, check whether the failed call went through before retrying it once, so the retry never files a duplicate. If it still fails, stop. Leave the tickets already created in place and never delete one. Print their keys, name the parent as incomplete, and hand back the bodies and relations that are missing, with the blocker named.

**Done when** every ticket in the set is accounted for once: its key has been printed, or its body has been handed back with the blocker named. Any missing relation is named too.
