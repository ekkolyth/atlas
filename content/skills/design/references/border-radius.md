# Border radius

Cards, panels, buttons, images, screenshots, and nested surfaces.

- Give closely nested rounded elements concentric radii. Define the relationship with CSS variables and `calc()` so the math is enforced: `rounded-(--radius) p-(--padding)` on the outer element, `rounded-[calc(var(--radius)-var(--padding))]` on the inner one.
- Round images and screenshots with `min()` and viewport units, not a fixed `rounded-*`: `rounded-[min(1vw,var(--radius-xl))]`. The radius matches the intended value at full desktop width and shrinks in proportion as the screen narrows.
