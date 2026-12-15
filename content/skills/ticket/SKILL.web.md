---
name: ticket
description: "Fork — file the agreed design in EkkoOS tickets: one ticket, or a parent ticket with dependency-linked sub-tickets when the work slices into verticals. No repo needed."
---

# Ticket

This is the web variant of `ticket`, and it differs because there is no repo here: nothing can be checked against code, so a claim the conversation left open is marked `[unstated]` instead of verified.

A discussion forks two ways: carry on and build it, or leave it for the tracker. This is the **not now** side of that fork. It writes no plan and no code; its deliverable is tickets in EkkoOS, not prose in chat.

Everything the tickets say comes from what the conversation settled. Do not interview the user for more; the only questions this skill asks are the gates named below.

## 1. Set the anchor

The **anchor** is the design as the user settled it — retained, not improved: the deliverable and its owner, what it depends on, the layers and names the user gave, and the outcome each piece must make true.

User corrections replace earlier assumptions. Do not retain, hedge, or offer alternatives to a corrected architecture, and never swap a named shape for a cleaner-but-different abstraction.

Separate what was settled from what was merely raised. Claims about existing systems that nobody verified go into the tickets as assumptions or `[unstated]`, never as facts.

**Done when** every named architectural concern has a place in the anchor, and every unverified claim is flagged as such.

## 2. Size the work

Sizing comes from the design's own structure, not from ambition in either direction.

- **One deliverable, one owner** → one ticket.
- **Several verticals** → a **parent ticket** with one sub-ticket per vertical. A vertical is independently ownable, separately verifiable, and carries its own blast radius. The dependency edges become real blocking relations between the sub-tickets; the parent's description carries the overview.

Never inflate one requested ticket into a roadmap, and never cram a multi-vertical design into one ticket. Downstream consumers that aren't part of the design are named in the parent's description as out of scope — no ticket.

Present the proposed split — titles, one-line scopes, dependency edges — and get the user's confirmation. This is the one gate before publishing: invoking the skill was already the request to file.

**Done when** the user has confirmed the set of tickets and their edges, or confirmed the single ticket.

## 3. Choose the altitude

Write each ticket at the **altitude** of a mid-sized implementation slice: logical pieces, boundaries, ownership, important examples — no props, callbacks, algorithms, file-by-file edits, or implementation order, and no floating generic objectives when the design names concrete layers.

**Done when** an engineer can understand each slice and its boundaries without an implementation plan.

## 4. Write the bodies

Each body reads cold — written for someone with no access to this conversation:

- Current state as the conversation established it, with `[unstated]` marking what nobody verified.
- What a build or fix has to make true, as observable outcomes.
- Dependencies on and from the other tickets in the set.
- A slot the design deliberately left undecided is marked undecided, never filled with invented content.

**Done when** every section is filled from real conversation content, and nothing is a placeholder except slots the design left open.

## 5. Publish

Reach EkkoOS tickets through the `tickets_*` tools. If the project is not already established in the conversation, list the projects with `tickets_projects_list` and ask which one the work belongs to. Read the existing labels with `tickets_labels_list`; apply the ones that fit — creating a label is a user choice.

- **Parent shape:** create the parent ticket with `tickets_create`; its description is the overview — the work, the dependency graph, out-of-scope consumers, open decisions. Create one sub-ticket per vertical with `tickets_create`, passing the parent's key as `parent`. Wire each confirmed edge with `tickets_relations_add`, `kind: blocks`, where `from` is the blocking ticket.
- **Single shape:** create the one ticket the same way.

Leave `status` unset. Tickets carry no AI mention and no attribution trailer. Print every created ticket key.

If the EkkoOS tools are unavailable, hand the finished bodies back in chat, say exactly what was missing, and stop. Never create a parent without all of its sub-tickets and relations.

**Done when** every ticket key has been printed, or the bodies have been handed back with the blocker named — never both, and never neither.
