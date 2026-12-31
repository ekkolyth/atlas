# Simpler

Removing what doesn't earn its place in an existing screen or section: repeated information, competing actions, decoration, extra structure, extra words. Open this only when the user asks for a named target to be simpler, cleaner, or less cluttered.

## Procedure

1. Name the one main thing a user comes to the target to do. If the code doesn't make it clear, **ask the user**.
2. List every element in the target and mark each one: keep, merge with another, show only when needed, or remove.
3. Anything marked remove that is a feature, an option, or information a user needs to make a decision is the user's call. **Ask the user** with the list before cutting it.
4. Apply the marks in this order: structure, visuals, layout, interaction, copy.
5. Tell the user what was removed, what moved, and where each moved item now lives.

**Done when** every element left serves the main task or was kept by the user, every remaining function is still reachable, and the user has the list from step 5.

## Rules

- Everything outside the named target stays as it is.
- One primary action per view. A few secondary actions sit below it in weight, and the rest move behind a menu or a disclosure.
- Say each thing once. Remove a heading that restates the line under it, and information that already appears elsewhere on the screen.
- Merge what belongs together: similar buttons, split forms, related content in separate blocks.
- Show detail only when it is needed, behind one clearly labeled entry point.
- Remove borders, shadows, and backgrounds that don't show grouping or importance. Follow [Surfaces](surfaces.md): white space first, then a divider, then a card. Never put a card inside a card.
- Remove wrappers that add nesting and nothing else.
- Cut color down to the tokens that carry meaning. Status colors stay, each with a second cue such as an icon or a label ([Accessibility](accessibility.md)).
- Use fewer steps of the type scale and fewer weights within the target. The shipped `core/frontend/typography.md` rule owns the scale.
- Use one spacing scale, and replace one-off gaps with its steps.
- Prefer a single column read top to bottom over a grid, when the content allows it. Pick one alignment and keep it.
- Offer fewer choices. Set a sensible default for the common case and ask only when the answer changes something.
- Remove a step from a flow when the flow still works without it.
- Shorten copy by cutting filler and keeping meaning. Use active voice and plain words. [Copywriting](copywriting.md) has the rules, and changing a claim is the user's call.
- Simple still has to be clear. Labels stay, something still stands out, and a task that is complicated keeps the controls it needs.

## Check

- The main task takes the same number of steps or fewer.
- Every function that was reachable before is still reachable, or the user agreed to cut it.
- It is obvious what matters most in the target.
- Labels and accessible names are intact ([Accessibility](accessibility.md)).
- Finish with [Polish](polish.md).
