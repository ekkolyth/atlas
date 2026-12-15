# Minutes output schema

Render the pasted meeting into exactly this structure. Standard markdown only, so it survives being pasted anywhere. Apply the `grounded` rule throughout — gaps are `[unstated]`, never invented.

```markdown
# Minutes — {Title}

**Date:** {YYYY-MM-DD} · **Duration:** {or [unstated]}
**Organizer:** {name or [unstated]} · **Goal:** {one line}
**Present:** {names} · **Absent:** {names or [unstated]}

## Summary
{2–3 sentences: what it was for, what came out of it.}

## Decisions
- **{decision}** — decided by {who} · {1-line rationale or [unstated]}

## Action Items
- [ ] **{desc}**
    - Owner: {name}
    - Due: {date or [unstated]}
    - Acceptance: {criteria or [unstated]}

## Points of Contention
- **{topic}** — {positions, who's on which side} · Status: unresolved

## Discussion Notes
### {Topic}
- {substantive point}
- ⚠ contested: {disagreement, inline where it came up}

## Open Questions / Parking Lot
- {question} — {next step / suggested owner or [unstated]}

## Risks / Blockers
- **{risk}** — impact: {…} · mitigation owner: {name or [unstated]}

## Next Meeting
{date + objectives, or omit this section entirely if not discussed}

## References
{links/tickets mentioned, or omit this section entirely if none}
```

## Render rules

- Decisions and Action Items sit above Discussion Notes — fast scan first.
- Contention renders twice: inline `⚠ contested:` in Discussion Notes AND aggregated in Points of Contention.
- Empty-section rule: omit **Next Meeting** and **References** entirely if nothing applies. **Decisions**, **Action Items**, **Risks / Blockers** always render — write `_None_` if empty, since absence is signal.
- Action items are the only interactive part of the record — the meeting already happened, everything else is history. They render as unchecked GFM task-list items (`- [ ] …`) so they arrive as real checkboxes wherever they are pasted. Nothing else in the document uses a checkbox. Always carry Owner · Due · Acceptance (any of which may be `[unstated]`).
- Sub-facts under an action item (Owner / Due / Acceptance) render as an indented `- ` bullet list under the checkbox so they nest visually without becoming their own checkboxes.
