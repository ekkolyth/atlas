# Delegated repair

Create the assigned report as soon as work starts. Execute only the parent’s
bounded repair brief: supplied cause, owned files, report path, and verification
evidence; a plan is optional when those are sufficient. Do not dispatch
subagents, invoke nested `/repair`, launch reviews, or run a final review. The
parent owns broader verification and runs it once at the affected group boundary.

For behavioral defects, load the installed `testing` skill and run it in
building mode for the regression test, then reuse the supplied reproduction and
observe red for the diagnosed cause before the minimal fix. Its seam must
preserve the triggering interaction; an inadequate seam or unavailable
environment needs an approved alternative and explicit coverage limits. Preserve
the original scenario for green verification. For mechanical or content-only
work, follow the router-resolved `verification.md` rule and run the assigned
existing checks. If the stated cause contradicts the code, or a required model,
contract, or design decision is missing, return contradiction, evidence, and
decision needed; do not invent either.

Commit only owned changes through `/commit`. Keep evidence in the assigned
report and return status, report path, and one verification line.
