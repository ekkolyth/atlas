# The artifact contract

Each stage of work hands the next one a written artifact. The contract below is what that artifact must contain for the next stage to consume it without going back to the conversation. An artifact missing a contract item is not shorter — it has pushed its missing half onto whoever reads it next.

## Contracts

**Spec** — what is being built and why, the behaviour a reader can check the result against, the constraints that bind every part of it, and the decisions already settled with the reasoning that settled them. Where applicable, retain the approved model definition, human approval, compatibility evidence, and executable validation status. Where the work adds or changes an interface, the spec shows the caller's usage — what a consumer imports, calls, and gets back, in two or three realistic call sites — and the types follow from that usage; when they disagree, change the types, not the usage. The spec names at least one alternative that was considered, with one line on why it lost, and states each tradeoff accepted as "we accept X in exchange for Y", so a later reader can tell a deliberate choice from an oversight. Explicitly out of scope counts as content: an unstated exclusion gets built.

**Plan** — an ordered set of tasks derived from a named spec. Each task states the files it creates or modifies, the interfaces it consumes from earlier tasks and produces for later ones, whether the tree is green when that task ends, and steps concrete enough to execute without re-deriving anything. Preserve applicable model approval, compatibility evidence, and observed model/contract validation status, scheduling passing checks before dependent behavior. No task refers to a name that no task defines. A task that ends red names the later task that supplies the missing piece — an executor sees one task at a time and otherwise reads its own broken build as the plan being wrong.

**Thread set** — every thread with its status, its evidence, and its resolution, in the format the skill body defines. A resolved thread carries the citation or the recorded answer that resolved it; an open one carries the single question still outstanding and who owns it. Open threads do not block delivery — an open thread with nobody routed to it does.

**Handoff** — what the next agent must accomplish, the boundaries of what it may touch, and pointers to the prior artifacts by path or URL. It points; it does not restate what it points at.

**Ticket** — the problem in plain words first: what goes wrong, or for new work what people can't do today, who it affects, and what should be true instead. Then the observable behaviour, how to reproduce it or where it was seen, and what a fix or a build would have to make true. Written for a reader with no access to the conversation that produced it.

**Todo** — a **Current state** part naming the wrong behaviour today, with the `file:line` and offending code shown where that clarifies faster than prose, plus an **Expected Behavior** list of observable outcomes a fix or build must make true. Written for a reader with no access to the conversation that produced it, in a peer's voice, and handed back in chat rather than filed to a tracker — the heavier detail a spec or plan carries (verification, inline rules, scope, dependency edges) stays out; that's `/ticket`'s job.

## Where the artifact goes

Resolve the location in this order and stop at the first that applies.

1. **The repository has an atlas** — write to `.agents/atlas/docs/specs/` and `.agents/atlas/docs/plans/`, one file per artifact, named so the set sorts usefully. Check whether the atlas is version-controlled before assuming the artifact travels with the branch.
2. **The repository has no atlas** — follow whatever documentation convention the repository already uses, or ask the user once where it should go. Never create an atlas to hold an artifact; a directory invented for one file becomes a convention nobody agreed to.
3. **No usable filesystem** — the artifact is the deliverable. Produce it in the conversation, clearly delimited, complete enough that the user can save it verbatim without editing it into shape.
