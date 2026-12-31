# Bolder

Raising one flat section to the strength its neighbors already have, using what the page already owns. Calm, minimal UI is the default, so open this only when the user asks for a named section to be bolder, stronger, or less flat.

## Procedure

1. Name the target section and confirm everything else stays. If the request doesn't say which section, **ask the user**.
2. Read the neighboring sections and list what they do that the target doesn't: the heading size and weight they reach, a shape or pattern they repeat, their accent token, how dense or open their spacing is.
3. Pick one item from that list and apply it to the target at the same strength the neighbors use.
4. Turn down the rest of the target so that one change is easy to see.
5. Read the target with its copy blanked out. The layout alone should still show what the section is and what matters most in it. If it only works once the words are back, the change was text size and nothing else, so go back to step 3.

**Done when** the target matches the strength of its neighbors, the blanked-copy read passes, and nothing outside the target changed.

## Rules

- Everything outside the named target stays as it is: its neighbors, the page layout, the shared components.
- Use only colors, fonts, radii, shadows, and components the page already has. When they can't express the change, stop and **ask the user**. Name the exact addition and what it would do.
- The size and weight limits in the shipped `core/frontend/typography.md` rule still hold. The strongest heading on the page is the ceiling.
- Make one change completely. Several half-strength changes read as noise, and a section where every element got louder reads flatter than before.
- Give the target a different pace from the sections around it, tighter or more open, so it stands out while scrolling.
- Keep the existing copy and claims unless the user supplies replacements. When the change depends on evidence the page lacks, such as a number, a quote, or a screenshot, **ask the user** for it.
- An image slot has a job: to show the product or prove a claim. Fill it with something the subject really has, never a decorative stock photo.
- Links, buttons, and forms in the target work exactly as before.
- More effects is the wrong answer to "bolder". [Generic looks](generic-looks.md) lists the ones to stay away from.

## Check

- A diff of the change touches only the target.
- No new color, font, radius, shadow, or component appears in it.
- The section still looks like the same product, only more sure of itself.
- Finish with [Polish](polish.md).
