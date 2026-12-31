# Quieter

Lowering the intensity of UI that is too loud, while keeping it recognizably this product. Open this only when the user asks for a named screen or section to be quieter, calmer, or toned down.

## Procedure

1. Name the target and confirm everything else stays. If the request doesn't say what is too loud or what must survive, **ask the user**.
2. List what makes the target loud: strong colors, many colors, heavy weights competing, large sizes everywhere, decoration (gradients, glows, patterns, stacked shadows), motion, or sheer number of elements.
3. Choose the one or two elements that stay strong. Everything else in the target steps back.
4. Lower each source on the list, using the rules below.
5. Compare the result with [Generic looks](generic-looks.md). If it now matches one, bring back the element from step 3 that carried the product's character.

**Done when** every source on the list is lowered, one or two elements still lead, and the target doesn't match a generic look.

## Rules

- By surface kind. **App** and **docs**: less visual noise, meaning fewer accent backgrounds, flatter cards, less color, less motion, so the screen gets out of the way of the task. **Marketing** and **showcase**: fewer colors, more white space, lighter type. The drama goes down but the page keeps its point of view.
- Stay inside the project's semantic theme tokens. Lower color by using the accent token in fewer places and letting the neutral tokens carry more. A softer shade the theme doesn't have is a new color, so **ask the user**.
- Keep color on the few places where it means something: the primary action, status, the current item.
- Text on a colored background uses that background's paired foreground token.
- Step weights and sizes down within the scale in the shipped `core/frontend/typography.md` rule. Hierarchy then comes from size, weight, and space instead of color.
- Remove decoration that has no job: gradients, glows, blurs, patterns, stacked shadows. Thin or drop borders following [Surfaces](surfaces.md).
- Add white space between groups and even out spacing that jumps between extremes.
- Bring off-grid elements back into alignment and narrow the gap between the largest and smallest sizes.
- Keep motion that tells the user something and remove the rest. What stays moves a shorter distance and settles without a bounce. [Motion](motion.md) has the values.
- Some things must stay strong. Text keeps its contrast ([Accessibility](accessibility.md)), controls still look clickable, and the target keeps a clear first, second, and third thing to read.
- Quiet is not gray. Keep some color and at least one element with weight.

## Check

- The user's task in the target is as easy as before or easier.
- Long text is more comfortable to read.
- The target still has a visible order of importance.
- It still looks like this product, checked against [Generic looks](generic-looks.md).
- Finish with [Polish](polish.md).
