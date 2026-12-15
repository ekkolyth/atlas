---
name: ticket
description: "[atlas] use when filing an agreed design in EkkoOS tickets — one ticket or a parent ticket with dependency-linked sub-tickets"
disable-model-invocation: true
---

A design or a spec forks two ways: continue here, into `blueprint` then `implement`, or leave it for the tracker. `ticket` is the **not now** side of that fork. It writes no plan and no code; its deliverable is tickets in the tracker, not prose in chat.

Everything the tickets say comes from what was already settled before the fork — the conversation, the spec if one was produced, and the repo itself. Do not interview the user for more; the only questions this skill asks are the gates named below.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Set the anchor

The **anchor** is the design as the user settled it — retained, not improved. Identify:

- The deliverable and its owner.
- Shared packages, services, or contracts it depends on.
- The layers, boundaries, and names the user gave or approved.
- The outcome each piece must make true.

Read the code the discussion touched, far enough to state the current behaviour rather than the remembered one — a claim about what exists today is checked, not recalled. Consult the atlas per the `consult-atlas-first` rule so the tickets speak the project's vocabulary and don't reopen recorded decisions.

User corrections replace earlier assumptions. Do not retain, hedge, or offer alternatives to a corrected architecture, and never swap a named repository shape for a cleaner-but-different abstraction.

**Done when** every named architectural concern has a place in the anchor, and every claim the tickets will make about current behaviour has been checked against the code.

## 2. Size the work

Sizing comes from the design's own structure, not from ambition in either direction.

- **One deliverable, one owner** → one ticket.
- **Several verticals** → a **parent ticket** with one sub-ticket per vertical. A vertical is a piece that is independently ownable, separately verifiable, and carries its own blast radius — a different package, service, or deploy surface is the usual tell. The dependency edges between verticals become real blocking relations between the sub-tickets; the parent's description carries the overview.

Never inflate one requested ticket into a roadmap, and never cram a multi-vertical design into one ticket. Downstream work that merely *consumes* a vertical but isn't part of the design is named in the parent's description as out of scope — it does not get a ticket.

Present the proposed split — titles, one-line scopes, dependency edges — and get the user's confirmation. This is the one gate before publishing: invoking the skill was already the request to file.

**Done when** the user has confirmed the set of tickets and their dependency edges, or confirmed the single ticket.

## 3. Choose the altitude

Write each ticket at the **altitude** of a mid-sized implementation slice:

- Name logical pieces, component categories, package boundaries, and important examples.
- Include folder or package names when they clarify ownership, and component names when the user gave them or they define the architecture.
- Do not descend into props, callbacks, algorithms, file-by-file edits, or implementation order.
- Do not float above the work with generic objectives ("build a native experience") when the design names concrete layers.

**Done when** an engineer can understand each slice and its boundaries without receiving an implementation plan.

## 4. Write the bodies

Each body follows the **Ticket** contract in [the artifact contract](../investigate/references/artifacts.md). An agent picks it up cold — no access to this conversation — so it has to stand on its own. Write it per `writing.md`, in a peer's voice, not a formal report: short, direct, only what changes what the assignee does.

- Current state, cited from the code read in step 1 — real paths, counts, field types. Show the offending lines where that's faster than describing them.
- What a build or fix has to make true, as observable outcomes.
- Verification, and any repo rule that binds the work, stated inline so the reader needn't already know which rules exist.
- Dependencies on and from the other tickets in the set.
- A slot the design left undecided is marked undecided, never filled with invented content.

**Done when** each body stands on its own in a peer's voice, carries the sections that apply with nothing padded to fill space, and holds no placeholder except slots the design left open.

## 5. Publish

Resolve the tracker from the atlas: `tools/issue-tracker.md` at `.agents/atlas/`. Its frontmatter names the approved tracker and, under `project`, the EkkoOS ticket project key to file under. Confirm the key exists with `tickets_projects_list`. If the entry is missing, or the key isn't in that list, ask which project the work belongs to and offer to write the entry — don't guess, and don't fall back silently.

Reach EkkoOS tickets through the `ekkoos` MCP server's `tickets_*` tools (locate them with tool search). Read the existing labels with `tickets_labels_list` first; labels are shared across projects. Apply the ones that fit — creating a label is a user choice, not a default. Then:

- **Parent shape:** create the parent ticket with `tickets_create`; its description is the overview — what the work is, the dependency graph, out-of-scope consumers, and any open content decisions. Create one sub-ticket per vertical with `tickets_create`, passing the parent's key as `parent` and the confirmed titles and bodies. Wire each confirmed edge with `tickets_relations_add`, `kind: blocks`, where `from` is the blocking ticket.
- **Single shape:** create the one ticket with `tickets_create`.

Leave `status` unset so tickets land in the project's default status. Tickets carry no AI mention and no attribution trailer. Print every created ticket key.

If the EkkoOS tools are unavailable — the MCP server isn't connected or isn't authenticated in this environment — hand the finished bodies back in chat, say exactly what was missing, and stop. Half-published sets are worse than unpublished ones: never create a parent without all of its sub-tickets and relations.

**Done when** every ticket key has been printed, or the bodies have been handed back with the blocker named — never both, and never neither.
