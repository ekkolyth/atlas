# Polish

The last pass over an existing screen or flow before it ships: fixing what is broken, missing, or inconsistent, without changing the design. Open this only when the user asks to polish or tidy up a named target, or when another reference ends by pointing here.

## Procedure

1. Read what the target should match: the theme tokens, the shared components, and the neighboring screens and flows.
2. Use the target in the browser at narrow and desktop widths, with mouse, keyboard, and touch. Try long, missing, and slow content. Write down each defect.
3. Sort each defect by cause: a value the theme lacks, a one-off that a shared component should replace, a mismatch with similar screens, or a local mistake. Fix each one at the narrowest place that is correct.
4. Fix the defects in this order:
   1. Tasks that are broken or blocked, lost data, a state that misleads, a path that keyboard or screen reader users can't take.
   2. Missing states: loading, empty, error, success, disabled, no permission ([States](states.md)).
   3. Hierarchy and consistency that has drifted from the neighbors: flow, naming, responsive layout, tokens, and components.
   4. Visual and motion inconsistencies.
   5. Cleanup of code and assets.
5. Go through the whole path again, the same way as in step 2.

**Done when** the second walk-through finds no defect from groups 1 to 4, and the diff holds only the fixes.

## Rules

- Polish keeps the design, the content, and the behavior. When the design itself is the problem, say so and stop. Recommend [Bolder](bolder.md), [Simpler](simpler.md), or a redesign, and let the user choose.
- Everything outside the named target stays as it is.
- Bring the whole target up to one level. Don't perfect one corner while the rest stays below it.
- A value the theme lacks is a new token, and a new token is the user's call. **Ask the user**.
- Flow: the target uses the same names, the same save pattern, and the same way of revealing detail as the screens next to it. Arriving, empty, and recovery states lead into each other with no dead end.
- Layout: align to the project's spacing scale, and adjust by eye where the numbers are right but it looks off. Related items sit close together and groups sit apart.
- Type: text with the same job has the same style. Check line length, wrapping, zoom, and longer translated strings.
- Color and images: use semantic tokens in every theme. Check contrast for text, controls, and focus in every state ([Accessibility](accessibility.md)). Icons come from one family. Images have an aspect ratio, so the layout doesn't shift, and alt text.
- Interaction: every control has its default, hover, focus, active, disabled, loading, error, and success states, a visible focus ring, a sensible tab order, a label, and a large enough touch target.
- Motion: make existing motion consistent and interruptible ([Motion](motion.md)). Add none to show that polish happened.
- Copy: make terms, capitalization, and punctuation consistent ([Copywriting](copywriting.md)). Changing a claim is the user's call.
- Cleanup: remove debug code, dead styles, and duplication this pass created.

## Check

- The console is clean, and nothing shifts while the page loads ([Performance](performance.md)).
- Every state, width, theme, and input method was checked in the browser.
- Each check in [UI checks](ui-checks.md) holds for the changed code.
- The project's formatter, linter, typecheck, and tests exit 0.
- The diff has no accidental churn and no temporary files.
