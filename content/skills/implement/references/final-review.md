# Final review and repair

The parent run owns this finish stage. Read the ledger first. After all implementation tasks and group gates complete, invoke `/pr-review` **once**, at `frontier`, against the intended merge base and committed implementation head, passing the run's scale. Do not also invoke `/review` on the whole branch.

Before dispatch, append one ledger line with `final-review: started`, pinned base/head SHAs, and report path. On completion mark `completed` with that path. On resume, retrieve the report or inspect the running agent; never restart the full review. If it failed partway, resume only missing dimensions or verification from saved artifacts. If recovery is impossible, report the incomplete review and seek direction rather than claiming success or silently launching another.

## Route findings

Combine final findings with unresolved minor/nit findings retained from group reports; deduplicate and check they still apply to the pinned head. Category and severity are separate: Important/Critical always take the serious route, including naming or consistency findings. Refuted findings are not repair tasks; `NEEDS_EVIDENCE` stays unresolved.

Serious findings — Important/Critical, including unresolved serious evidence — first go to `frontier` judgment, by the orchestrator or a bounded decision delegate. Require the mechanism, inspected working precedent, evidence its assumptions apply here, exact scope, and verification. If existing patterns fully determine the solution without changing approved contracts, the fix joins the repair work below with that evidence. Otherwise return a numbered list to the human: failure, evidence, unresolved decision, and concrete options. Confidence alone is not evidence. Do not patch an unexplained failure or invent a new contract.

Subjective smells, unresolved design preferences, and unclear cosmetic preferences also return to the orchestrator for a decision; a low severity is not permission to guess. Apply [Standards versus smells](../../review/SKILL.md#3-identify-the-standards-sources). Naming and consistency fixes cover cited findings only, with no new repository audit.

**Batch repair by file, never by category.** One file has exactly one repair worker. Findings that share a file — directly, or through another finding spanning both — go to the same `mid` delegated `/repair` worker, whatever their severity or category. A small run's whole list normally goes to one worker. Give each worker its own brief/report paths and file ownership. Run workers sequentially when their dependencies overlap. Resolved work can progress while human decisions remain pending. No actionable findings, no agents.

## Verify and close

Repair workers execute directly in delegated mode; the parent owns verification and completion. Use behavioral reproductions for defects and reference/lint/type checks for convention changes. Inspect the repair diff and evidence against the assigned findings; commission focused `frontier` verification only for unresolved doubts, never another full `/pr-review`. New serious defects follow the same evidence/human route.

Record repair report pointers and the final repaired head in the ledger separately from the reviewed head. Retain the sparse codebase decisions described in the dispatch policy, not routine routing history. Close only when findings have recorded outcomes; unresolved evidence or human choices remain visible in the final response.
