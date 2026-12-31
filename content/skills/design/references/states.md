# States

The states a component and a screen need beyond the one with ideal data: interaction states, loading, errors, empty states, and content that is longer, larger, or smaller than expected. A rule the project has for async results or for form validation wins over this file. [Copywriting](copywriting.md) covers the words.

## Component states

- Build every interactive component with all seven states: default, hover, focus, active, disabled, loading, and error. Use the project's primitive where it has one, since the primitive already carries them.
- Keep one look per state across the project. A save button looks the same on every screen, and so does a disabled input.
- Hover follows [Interactivity](interactivity.md). Focus rings follow [Buttons](buttons.md) and [Form controls](form-controls.md).
- An overlay (dropdown, popover, tooltip, menu) must escape a parent that clips overflow. An absolutely positioned panel inside `overflow-hidden` or `overflow-auto` is cut off. Use the project's popover or dialog primitive, the native `<dialog>` or popover API, or a portal.

## Loading

- Show a skeleton in the shape of the content that is coming. Keep spinners out of the middle of content; a spinner fits inside the control that started the work.
- Give the skeleton the size of the loaded content, so nothing shifts when the data arrives. See [Performance](performance.md).
- Cover each kind of load: the first load, loading more, and a refresh of content already on screen. A refresh keeps the current content visible.
- A control that started a request shows that it is in flight. Decide what a second press does, so it cannot create a duplicate.

## Errors

- An error says what happened and gives the way forward: retry, edit, or go back. The wording follows [Copywriting](copywriting.md).
- Keep what the user entered. A failed submit shows the form again with every value still in place.
- Contain a failure to the part that failed. One widget that can't load shows its own error while the others keep working.
- Tell the failures apart, because each has a different next step: not found, no permission, signed out, too many requests, and a server fault.
- Put a field error beside its field. It first appears when the user leaves the field, not while they are typing, and clears on the keystroke that fixes the mistake.

## Empty states

Tell these five apart. Each gets its own message and its own next action.

- **First use.** Nothing has been created yet. Say what will appear here and offer the action that creates the first item.
- **No results.** A search matched nothing. Show the query and offer a way to change it.
- **Filtered out.** Items exist but the active filters hide them. Say so and offer to clear the filters.
- **No permission.** The user can't see this content. Say why and how to get access.
- **Failure.** The content didn't load. This is an error, with a retry, and never reads as "nothing here".

## Content that doesn't fit

- Test every text slot with a long value: a name of 100 characters, a long title, a large number. Decide per slot whether it wraps, truncates on one line (`truncate`), or clamps to a set number of lines (`line-clamp-*`).
- Let long unbroken strings such as URLs and identifiers break with `break-words`.
- A flex or grid child that holds text needs `min-w-0` before it can shrink or truncate. See [Flexbox layout](flexbox-layout.md).
- Size a text container by its padding and let it grow with its content. A fixed width on a button or label breaks as soon as the text changes.
- Test the short end too: an empty string, a single character, a missing optional field.
- Check a list with zero items, one item, and thousands. One item should look deliberate, with no stretched card and no orphaned divider. A list that can grow without limit is paginated or virtualized; see [Pagination](pagination.md) and [Performance](performance.md).
- A custom drag surface or slider clears its dragging state when the gesture is cancelled, the pointer is released outside it, or the window loses focus. The next press works without a reload.

## Check

- Each interactive component has all seven states.
- Each data region has a loading state, an error state, and the empty states that can occur for it.
- Each text slot has been tried with a very long and a very short value.
