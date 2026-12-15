# Buttons

Primary and secondary buttons, CTAs, icon buttons, destructive actions, form actions, and touch targets. Use the project's button component; these rules shape it and how it is used.

## Hierarchy

- Only one primary button per page. Scan the whole page: every other button uses a secondary style (soft or muted, outline, or ghost). Treat a dialog as its own page.
- The primary button is always the most prominent. A secondary button is never higher contrast.
- A destructive action such as "Delete" uses a secondary style by default. Use the primary style only when the destructive action is the page's or dialog's primary action, such as a confirm-delete dialog.
- Any button that isn't the form's primary submit is an inline form action: change photo, upload file, generate password, resend code, add item. Give it a secondary style and the smaller of the two button sizes, so it is never the same height as the submit button.

## Styling

- When a button has a shadow, follow [Shadows](shadows.md). Never pair `shadow-*` with a solid gray border; use `ring-1 ring-black/5` or `ring-1 ring-black/10`.
- A primary button with a ring uses a solid ring in the button's own background token, not a reduced-opacity ring.
- A solid button needs a custom focus ring: `focus-visible:outline-*` with `focus-visible:outline-offset-2`, in the theme's ring token.

## Sizing

- Use less horizontal padding: `px-3 py-2`, not `px-4 py-2`; `px-4 py-3`, not `px-5 py-3`.
- In application UIs (dashboards, settings, admin), use `text-sm` with compact padding, never `text-base`. The rendered height stays within 28-38px, including any outer wrapper or ring. A `p-px` border wrapper adds 2px.
- Use at most two button sizes per application UI, at least 6px apart in height.
- A button with a leading or trailing icon takes asymmetric padding, never symmetric `px-*`. Set the icon side's padding equal to the vertical padding: `py-2 pr-3 pl-2` (left icon), `py-2 pr-2 pl-3` (right icon), `py-1.5 pr-2.5 pl-1.5` (compact, left icon).

## Touch targets

- Small and icon buttons need a 48x48px touch target. Make the button `relative` and add this as a direct child:

  ```html
  <span class="absolute top-1/2 left-1/2 size-[max(100%,3rem)] -translate-1/2 pointer-fine:hidden" aria-hidden="true"></span>
  ```
