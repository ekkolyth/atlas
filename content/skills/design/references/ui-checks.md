# UI checks

The one definition of R1–R7. `design` runs the writer's checks while UI is built or reviewed; `ui-audit` runs the detection, fix, and confidence rules over existing code. Every check assumes you have read the source of the UI library's primitives you're using: the element each one renders, and the visual utilities it owns — its fingerprint (`bg-*`, `border*`, `rounded-*`, `shadow-*`, `text-<size>`, focus and hover states, sizing).

## R1 — Shadowing

- **What goes wrong:** A bare element renders where a library primitive already renders that element.
- **Writer's check:** Before writing a bare element, check whether a primitive renders it — `<Button>` for `<button>`, `<Input>` for `<input>` — and use the primitive.
- Detection: JSX tag matches a `semanticElement` in the registry.
- Fix pattern: replace bare tag with the primitive; map inline handlers and attributes 1:1.
- Confidence: high when the primitive is exported by a resolvable import path; medium when the file would need a new import.

## R2 — Reimplementation

- **What goes wrong:** A raw element rebuilds a primitive's shape from scratch, so it drifts from the primitive's look and states.
- **Writer's check:** Before writing a raw element with shape classes (`border`, `rounded-*`, `p-*`) and an input, card, button, or dialog role, check whether a primitive has that shape and use it. If no primitive covers it, stop and ask; don't invent one.
- Detection — **shape first.** A raw element carrying border-shape tokens (`border`, `rounded-*`, `p-*`) plus a semantic-role signal is a candidate. Confirm by checking whether the shape matches a primitive's shape footprint. Semantic-role signals:
  - **Input-shaped:** element wraps `<input>`/`<textarea>`/`contenteditable`, sits inside a `<label>` or `<form>`, has `role="textbox"`, or handles `onChange`/`onInput`.
  - **Card-shaped:** element sits at page/section top level, has heading + body children, or renders a list of tiles.
  - **Button-shaped:** element handles `onClick`, has `role="button"`, or is inside an interactive container.
  - **Dialog/panel-shaped:** rendered inside a portal, has `role="dialog"`, or shares `aria-*` attributes with the primitive.
- **The smell:** the primitive's canonical fingerprint tokens are ABSENT while the shape matches — the callsite reimplemented the primitive from scratch. That's the high-confidence catch.
- **Fine:** the primitive's fingerprint IS present on the raw element — likely a copy-paste from a callsite that also imports the primitive, or a duplicated wrapper. Still worth replacing, but lower priority (deduplication, not divergence).
- Fix pattern: replace wrapper + shape tokens with the primitive. If no primitive covers this shape → `ui-audit`'s `MISSING_PRIMITIVE` queue (its Phase 5).
- Confidence: high when shape matches, primitive fingerprint is absent, and role is unambiguous; medium when the role is inferred or the shape is partial; low when the shape is generic (bare `border rounded-md` with no other signal).

## R3 — Override-defeat

- **What goes wrong:** A call site overrides a style the primitive owns, so the primitive's look no longer holds there.
- **Writer's check:** Pass a primitive only spacing and layout classes through `className` — never a class whose base utility (`bg-*`, `border-*`, `text-<color>`, `rounded-*`, `shadow-*`) the primitive already sets. A deliberate deviation is the user's call; ask.
- Detection: a library primitive is in the JSX; the callsite's `className` prop contains tokens whose base utility (`bg-*`, `border-*`, `text-<color>`, `rounded-*`, `shadow-*`) collides with a fingerprint token owned by that primitive.
- Fix pattern: drop the colliding override. If the override is a deliberate deviation → tag `INTENTIONAL_OVERRIDE`, skip.
- Confidence: high.

## R4 — Clickable without `cursor-pointer`

- **What goes wrong:** A clickable element shows the default arrow cursor.
- **Writer's check:** Give every element with `onClick`, `onPointerDown`, or `role="button"` the `cursor-pointer` class unless its primitive already sets it. Tailwind v4 no longer sets it on `<button>`.
- Detection: element carries `onClick` / `onPointerDown` / `role="button"` (or is a `<Button asChild>` wrapping a bare element that is not `<button>`/`<a>`), and the resolved `className` does not include `cursor-pointer`.
- Fix pattern: append `cursor-pointer` to `className`.
- Confidence: high.

## R5 — Hardcoded color

- **What goes wrong:** A raw color bypasses the theme, so it breaks in dark mode and on a theme change.
- **Writer's check:** Take every color from a semantic token. No `#RRGGBB`, `rgb()`, `rgba()`, `hsl()`, or `oklch()` in `className` or `style` outside the UI library. If no token fits, ask.
- Detection: `className` or inline `style` uses `#RRGGBB`, `rgb(...)`, `rgba(...)`, `hsl(...)`, `oklch(...)` — outside the library itself.
- Fix pattern: replace with a semantic token (`text-foreground`, `bg-card`, `text-muted-foreground`, …). If no token exists → tag `TOKEN_MISSING`, ask.
- Confidence: high on exact matches to known tokens; medium otherwise.

## R6 — Off-scale sizing/spacing

- **What goes wrong:** An arbitrary size or spacing value sits off the Tailwind scale by a pixel or so.
- **Writer's check:** Use the scale. An arbitrary size or spacing value (`p-[13px]`, `text-[15px]`) within about 1px of a scale step is written as that step.
- Detection: `className` uses arbitrary values (`p-[13px]`, `text-[15px]`, `w-[212px]`, `gap-[7px]`) where the Tailwind scale covers the value within a small delta.
- Fix pattern: snap to the nearest scale value.
- Confidence: high when the delta is ≤ 1px or ≤ 0.05rem.

## R7 — Diluted / redundant semantic token

- **What goes wrong:** A call site fades or restates a theme token, so the theme no longer controls the color.
- **Writer's check:** Never fade a theme token at the call site (`bg-muted/10`, `border-border/50`, `text-foreground/70`) or restate a default the global CSS already applies (`border-border`). If the color is wrong, change the token in the theme.
- Detection:
  - **Opacity-modified semantic token** on any element: `bg-<theme-token>/NN`, `border-<theme-token>/NN`, `text-<theme-token>/NN` (e.g. `bg-muted/10`, `border-border/50`, `text-foreground/70` outside the approved tertiary `text-muted-foreground/70` case).
  - **Redundant restatement** of a global-default token: bare `border-border`, `border-t border-border`, or any variant where the color class matches what the global CSS already applies (see `tailwind.md` → Borders).
- Fix pattern: drop the opacity modifier; drop the redundant token (bare `border`, `border-t`).
- Confidence: high on exact matches; medium when the token could legitimately be a semantic promoted variant (`sidebar-border`, `card-border`, `input-border`).
