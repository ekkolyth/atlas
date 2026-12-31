# Shadows

Shadows on cards, modals, popovers, dropdowns, buttons, and other elevated surfaces.

- Never pair a shadow with a solid gray border. Use `ring-1 ring-black/5` or `ring-1 ring-black/10` instead.
- Never make an elevated element (card, modal, popover with `shadow-*`) darker than its canvas. Use the lightest surface token. A darker fill is fine for an inset panel or well that has no outer shadow.
- In dark mode, remove shadows. See [Dark mode](dark-mode.md).
- Don't use a colored glow or a hard offset shadow unless the user asks for it. See [Generic looks](generic-looks.md).

## Default

- An elevated surface gets a shadow with `ring-1`, as above.

## Pivot: one edge treatment

Use this only when the user asks for it, when the project's atlas records it, or in a mockup that shows options.

- **Shadow only:** a soft shadow and no ring or border. Suits a light, airy marketing page.
- **Border only:** a 1px `border` and no shadow. Suits a flat, dense app surface.
- Pick one for the whole project. Never put a 1px border under a wide soft shadow, and never mix the two treatments on one page.
