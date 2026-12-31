---
description: "Tailwind CSS — reach for the tailwind skill before writing utility classes, and when a class-merging helper is warranted."
applyTo: "**/*.tsx,**/*.jsx,**/*.css"
---

# Tailwind

This project styles with Tailwind. Load the `tailwind` skill before writing or
editing `className` strings, before choosing a spacing or text size, and before
touching a `@theme` block — it carries the v4 utility names, the scale, and the
border and dark-mode rules. Several v3 names still emit **nothing** in v4 rather
than erroring, so guessing a class silently drops the style.

Use the project's established component library and styling system — don't
introduce a second alongside it.

## Class-merging helpers

Don't reach for a class-merging helper (`cn()`, `clsx`, `twMerge`) at a call site
where the component already merges its own classes. Every shadcn component does —
it takes `className` and merges it internally, so wrapping the argument in `cn()`
is a no-op that spreads by imitation until it's on every element in the tree.
Pass a plain `className=""` string.

Use one where classes genuinely have to be resolved: conditional classes, or an
override that conflicts with a class the component already emits. That is the job
`tailwind-merge` exists for — `px-2` and `px-4` in one string otherwise resolve by
stylesheet order rather than by intent, which is invisible in review.
