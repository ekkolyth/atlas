# Interactivity

Hover states, transitions, animations, and active states.

- Add `hover:*` only to interactive elements: buttons, links, and other clickable things. Never put it on a static element.
- Don't add `transition-*` for hover color or background changes. Reserve transitions for elements that move or transform. See [Motion](motion.md) for timing.
- Give every clickable element `cursor-pointer` unless its primitive already sets it. Tailwind v4 no longer sets it on `<button>` (R4 in [ui-checks.md](ui-checks.md)).
