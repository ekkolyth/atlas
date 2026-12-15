---
name: relay
description: "[atlas] use when running one leg of a ticketed design — spec the next runnable sub-ticket and hand the baton on"
argument-hint: "<parent ticket key> — or the specific sub-ticket to run next"
disable-model-invocation: true
---

A design filed by `/ticket` is a parent ticket whose sub-tickets have dependencies between them. `relay` runs **one leg** of it: take the next runnable ticket from design through spec, leave the spec on the ticket, and hand a **baton** to whoever builds it.

One leg per invocation. Position is re-derived from the tracker every time, never remembered, so a ticket reordered or closed in the tracker's UI between runs is picked up correctly on the next one.

`relay` writes no code and produces no plan — the agent receiving the baton does that.

## The leg, end to end

```
open parent → order legs → dream → spec → POST SPEC TO TICKET → handoff → STOP
```

**A leg ends at the handoff, every time.** `dream` and `spec` are steps *inside* this
skill, not exits from it: each one ends by offering a fork, and inside a relay leg
**neither fork is yours to take** — you return here and continue down this list.

The two that get taken by mistake, both after `spec` returns:

- **`/blueprint` is not next.** It is the word you write *into* the baton for
  whoever picks it up. Writing it down and running it are different actions.
- **`/ticket` is not next either.** The ticket already exists — it is the thing
  this leg is running.

After `spec` comes step 5: post the spec on the ticket. Then step 6: the handoff.
Then stop.

**One leg per invocation.** Finishing the handoff does not earn the next ticket —
re-invoking `relay` does.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Open the parent

Resolve the tracker from the atlas: `tools/issue-tracker.md` at `.agents/atlas/`. Its frontmatter names the approved tracker and, under `project`, the EkkoOS ticket project to work under. Missing entry → say so and stop; do not guess a tracker.

Load the parent ticket named in the arguments with `tickets_get`; a sub-ticket key in the arguments resolves to its `parentKey`. No key → ask for the parent ticket key. Never work from the whole project's ticket list: it mixes this design with unrelated work.

The parent's `subTickets` are the legs. Call `tickets_get` on each sub-ticket for its status and its **dependency edges** — the `relations` entries of kind `blocks` and `blocked_by`. Edges to tickets outside the parent are still blockers; report them, but they are not legs.

**Done when** the parent's sub-tickets, their statuses, and their dependency edges have been read from the tracker.

## 2. Order the legs

Sort the sub-tickets by their dependencies. Report three groups: **done**, **runnable now** (every blocker complete), and **blocked** (naming what each waits on).

Where the tracker records no dependency edges at all, say so and ask the user for the order rather than inferring one from titles — a guessed order silently builds things against interfaces that do not exist yet.

Then pick the leg. One runnable ticket → name it and continue. Several → ask which, leading with the one that unblocks the most others. An explicit ticket in the arguments overrides all of this, but say plainly when it is blocked and by what.

**Done when** one ticket has been chosen and the user knows what it blocks and what it waited on.

## 3. Design the leg

Move the ticket to a `started` status per `issue-tracker.md` — resolve it by kind, don't hardcode a name — then invoke `dream` with the ticket as the seed.

The ticket body is the starting context, not a substitute for the design — it states what must become true, while `dream` settles how. Its **Depends on** section names interfaces earlier legs produced: read those tickets' posted specs rather than re-deriving what they decided.

When `dream` offers its fork, take neither branch — return here and continue to step 4.

**Done when** `dream` has produced a design the user approved and control is back in this skill.

## 4. Spec the leg

Invoke `spec`.

`spec` ends by offering `/blueprint` or `/ticket`. **Take neither.** Inside a relay
leg that fork is already resolved: the spec you just wrote is not built here and
not captured for later — it is posted to the ticket it came from, and handed on.
`blueprint` belongs to the agent receiving the baton, and naming it in the handoff
is the whole of your involvement with it.

Return here and go to step 5.

**Done when** the user has approved the written spec and nothing past it has been started.

## 5. Post the spec to the ticket

Post the approved spec as a comment on the ticket with `tickets_comments_create`.

This is load-bearing rather than bookkeeping. The artifact contract puts specs in the repository's atlas, and the atlas is typically untracked — so the file does not travel to a fresh checkout, another machine, or an agent working elsewhere. **The comment is the copy the baton can point at.** Post the spec itself, not a summary of it.

A comment holds at most 8000 characters. Where the spec is longer, split it across sequential comments rather than truncating it.

**Done when** the full spec is readable on the ticket and its key has been printed.

## 6. Pass the baton

Invoke `handoff`, scoped to this one ticket. It points rather than restates, so the Context section carries ticket keys and PR URLs — not their contents — and Suggested skills names `blueprint`.

Gather the links before writing it, because a baton whose reader has to go hunting is a baton half-passed:

- **This ticket** and **its posted spec comment**.
- **Every ticket it depends on**, each with its own spec comment — those specs are the interfaces this work builds against.
- **Open pull requests for this ticket or its blockers.** A blocker with a PR in flight is different from one nobody has started, and the receiving agent needs to know whether it is reading a spec or reviewing real code. `tickets_get` returns each ticket's pull request `links` with their state; where a ticket has none, match open PRs by a branch name that leads with its key.
- **The originating issue** where the ticket was migrated from another tracker, so history stays reachable.

State each link's relationship rather than listing bare keys or URLs — "blocked by, spec here, PR in flight" tells the reader what to do with it.

**Done when** every link above is either present or explicitly noted as not existing.

Then stop. Do not start the next leg: the baton has to be picked up before the ordering is worth recomputing, and the tracker is where that becomes visible.

**Done when** the handoff has been produced and the user knows that re-invoking `relay` runs the next leg.

## Red flags

- Invoking `blueprint` at any point. It is written into the baton, never run here.
- Invoking `ticket` at any point. The ticket already exists — it is this leg.
- Treating `dream`'s or `spec`'s closing fork as a decision to make rather than a
  step to return from.
- Reaching the handoff and starting the next ticket in the same invocation.
- Writing code, a plan, or a task list anywhere in the leg.
- Posting a summary of the spec to the ticket instead of the spec.
- Handing over a baton whose links were never gathered — a reader who has to go
  hunting got half a baton.
