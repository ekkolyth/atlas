# Shadows

Shadows on cards, modals, popovers, dropdowns, buttons, and other elevated surfaces.

- Never pair a shadow with a solid gray border. Use `ring-1 ring-black/5` or `ring-1 ring-black/10` instead.
- Never make an elevated element (card, modal, popover with `shadow-*`) darker than its canvas. Use the lightest surface token. A darker fill is fine for an inset panel or well that has no outer shadow.
- In dark mode, remove shadows. See [Dark mode](dark-mode.md).
