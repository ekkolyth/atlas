---
description: "Async results in UI — check the result still belongs to the current request, item, or dialog before applying it."
applyTo: "**/*.tsx,**/use-*.ts"
ecosystem: react
---

# Async Results

The user keeps going while a request, a debounce, or a save is in flight. By
the time it lands, the dialog may be closed and reopened, the form edited, or
another item selected.

- **Check before applying.** Before an async result changes state, confirm it
  still belongs to the current request, item, or open dialog. Capture the id
  or request number when the work starts and compare it when the result lands.
  If they differ, leave the current view's state alone.
- **Finish the old request's own work.** The check guards only the current
  view. A failed save is always reported, even after the user moves on. The
  request that set a pending flag clears it, unless a newer request now owns
  the flag; a change of item alone never skips the clear.
- **Handle a control that stays usable in flight.** Decide what a second tap
  does, so it cannot create a duplicate. When the user edits during a send,
  keep the edit: clear or replace only what was sent.
- **Index a changing list by id, not by position.** Selection, range anchors,
  and pending updates hold the item's id, because filtering, sorting, or a new
  item moves every position.
