---
name: tailwind
description: "[atlas] use when writing or reviewing className strings, @theme/@apply CSS, spacing or text sizes, dark mode, or a v3→v4 migration"
---

## Core Principles

- **Always use Tailwind CSS v4.1+** - Ensure the codebase is using the latest version
- **Do not use deprecated or removed utilities** - ALWAYS use the replacement
- **Never use `@apply`** - Use CSS variables, the `--spacing()` function, or framework components instead
- **Check for redundant classes** - Remove any classes that aren't necessary
- **Group elements logically** to simplify responsive tweaks later

Upgrading a codebase from v3 to v4, including the removed and renamed utility tables: [references/upgrading-to-tailwind-css-v4.md](references/upgrading-to-tailwind-css-v4.md).

## Layout and Spacing Rules

### Flexbox and Grid Spacing

#### Always use gap utilities for internal spacing

Gap provides consistent spacing without edge cases (no extra space on last items). It's cleaner and more maintainable than margins on children.

```html
<!-- ❌ Don't do this -->
<div class="flex">
    <div class="mr-4">Item 1</div>
    <div class="mr-4">Item 2</div>
    <div>Item 3</div>
    <!-- No margin on last -->
</div>

<!-- ✅ Do this instead -->
<div class="flex gap-4">
    <div>Item 1</div>
    <div>Item 2</div>
    <div>Item 3</div>
</div>
```

#### Gap vs Space utilities

- **Never use `space-x-*` or `space-y-*` in flex/grid layouts** - always use gap
- Space utilities add margins to children and have issues with wrapped items
- Gap works correctly with flex-wrap and all flex directions

```html
<!-- ❌ Avoid space utilities in flex containers -->
<div class="flex flex-wrap space-x-4">
    <!-- Space utilities break with wrapped items -->
</div>

<!-- ✅ Use gap for consistent spacing -->
<div class="flex flex-wrap gap-4">
    <!-- Gap works perfectly with wrapping -->
</div>
```

### General Spacing Guidelines

- **Prefer top and left margins** over bottom and right margins (unless conditionally rendered)
- **Use padding on parent containers** instead of bottom margins on the last child
- **Always use `min-h-dvh` instead of `min-h-screen`** - `min-h-screen` is buggy on mobile Safari
- **Prefer `size-*` utilities** over separate `w-*` and `h-*` when setting equal dimensions
- For max-widths, prefer the container scale (e.g., `max-w-2xs` over `max-w-72`)
- Use the shorthand when both axes match: `p-8`, not `px-8 py-8`; `inset-0`, not `inset-x-0 inset-y-0`. Keep the axes split when a variant overrides one of them, as in `p-8 md:px-10`.

## Typography Rules

### Line Heights

- **Never use `leading-*` classes** - Always use line height modifiers with text size
- **Always use fixed line heights from the spacing scale** - Don't use named values

```html
<!-- ❌ Don't do this -->
<p class="text-base leading-7">Text with separate line height</p>
<p class="text-lg leading-relaxed">Text with named line height</p>

<!-- ✅ Do this instead -->
<p class="text-base/7">Text with line height modifier</p>
<p class="text-lg/8">Text with specific line height</p>
```

## Color and Opacity

### Opacity Modifiers

**Never use `bg-opacity-*`, `text-opacity-*`, etc.** - use the opacity modifier syntax:

```html
<!-- ❌ Don't do this -->
<div class="bg-red-500 bg-opacity-60">Old opacity syntax</div>

<!-- ✅ Do this instead -->
<div class="bg-red-500/60">Modern opacity syntax</div>
```

Write opacity as a bare modifier: `bg-black/2`, not `bg-black/[0.02]`. Use brackets only for a value that isn't a multiple of `0.25`.

Never fade a theme token at the call site: no `bg-muted/10` or `text-foreground/70`. Change the token in the theme instead (R7 in [`design`'s UI checks](../design/references/ui-checks.md)).

## Borders

### Default: bare `border`

Use bare `border` (and directional variants: `border-t`, `border-b`, `border-l`, `border-r`, `border-x`, `border-y`) — the class provides only the width, and global CSS supplies the color. This is the correct choice for the overwhelming majority of surfaces.

It depends on the project actually setting a default border color. Stock v4 does not: `border-color` falls back to `currentColor`, so bare `border` there draws in the text color. Confirm the global exists before relying on it; where the design system promotes a border token instead, use the token.

```html
<!-- ✅ divider, card outline, input outline — all bare -->
<div class="border-t"></div>
<div class="border rounded-md"></div>
```

### Semantic promoted tokens

Approved shadcn-style promoted tokens are fine when the semantic distinction actually matters — a sidebar boundary that differs from a card boundary, an input outline that differs from a divider, etc.

```html
<!-- ✅ semantic distinction is real -->
<aside class="border-r border-sidebar-border">…</aside>
<div class="border border-card-border rounded-lg">…</div>
<input class="border border-input-border" />
```

If the promoted token would resolve to the same color as bare `border`, use bare `border` — the extra token is noise.

### Banned

- **Ad-hoc color:** `border-red-500`, `border-blue-400`, `border-slate-200`, etc. Colors live in the theme, not at callsites.
- **Opacity dilution:** `border/10`, `border-white/20`, `border-<token>/NN`. If the default border feels too heavy, adjust the token in the theme — never sprinkle `/NN` at callsites.
- **Redundant restatement:** `border-border` — identical to bare `border` under the default palette, so it just parrots the theme back at itself. Same for `border-t border-border`, `border-b border-border`, etc.

## Responsive Design

### Breakpoint Optimization

- **Check for redundant classes across breakpoints**
- **Only add breakpoint variants when values change**

```html
<!-- ❌ Redundant breakpoint classes -->
<div class="px-4 md:px-4 lg:px-4">
    <!-- md:px-4 and lg:px-4 are redundant -->
</div>

<!-- ✅ Efficient breakpoint usage -->
<div class="px-4 lg:px-8">
    <!-- Only specify when value changes -->
</div>
```

### Conditional Variants

- Hide an element with one conditional variant instead of `hidden` plus a re-applied display class: `flex items-center gap-x-6 max-lg:hidden`, not `hidden lg:flex lg:items-center lg:gap-x-6`; `not-dark:hidden`, not `hidden dark:block`.
- Use a `not-*` variant instead of a base value plus an override: `group-not-has-checked:opacity-0`, not `opacity-0 group-has-checked:opacity-100`. Put `not-` directly before the state it negates. `not-group-has-checked:` fires without a `group` parent, and `group-has-not-checked:` matches any unchecked element.
- Use the bare form of a variant: `data-closed:…`, not `data-[closed]:…`; `group-data-open:…`, not `group-data-[open]:…`.

## Dark Mode

### Dark Mode Best Practices

- Use the plain `dark:` variant pattern
- Put light mode styles first, then dark mode styles
- Ensure `dark:` variant comes before other variants

```html
<!-- ✅ Correct dark mode pattern -->
<div class="bg-white text-black dark:bg-black dark:text-white">
    <button class="hover:bg-gray-100 dark:hover:bg-gray-800">Click me</button>
</div>
```

## Gradient Utilities

- **ALWAYS Use `bg-linear-*` instead of `bg-gradient-*` utilities** - The gradient utilities were renamed in v4
- Use the new `bg-radial` or `bg-radial-[<position>]` to create radial gradients
- Use the new `bg-conic` or `bg-conic-*` to create conic gradients

```html
<!-- ✅ Use the new gradient utilities -->
<div class="h-14 bg-linear-to-br from-violet-500 to-fuchsia-500"></div>
<div
    class="size-18 bg-radial-[at_50%_75%] from-sky-200 via-blue-400 to-indigo-900 to-90%"
></div>
<div
    class="size-24 bg-conic-180 from-indigo-600 via-indigo-50 to-indigo-600"
></div>

<!-- ❌ Do not use bg-gradient-* utilities -->
<div class="h-14 bg-gradient-to-br from-violet-500 to-fuchsia-500"></div>
```

Reading theme values in CSS, the `--spacing()` function, or extending the theme: [references/working-with-css-variables.md](references/working-with-css-variables.md).

## Arbitrary Values

- In an arbitrary value, reference a theme token through its CSS variable, never `theme()`: `[stop-color:var(--color-emerald-500)]`, not `[stop-color:theme(colors.emerald.500)]`.
- Set an arbitrary radius from a theme variable: `--radius: var(--radius-xl)`, not `--radius: 16px`.
- Pixel values are fine for properties whose Tailwind scale is in pixels, such as `border-*` and `outline-*`.
- Use a bare value for an integer or a multiple of `0.25`: `z-999`, not `z-[999]`.
- Write arbitrary grid and flex ratios as whole numbers: `grid-cols-[21fr_19fr]`, not `grid-cols-[1.05fr_0.95fr]`. Multiply every value by the same factor to remove the decimals.

## Inline Styles

- For a static property with no utility, use an arbitrary property, never an inline `style`: `class="[animation-delay:300ms]"`, not `style="animation-delay: 300ms"`.
- Set a static CSS variable with an arbitrary property: `class="[--padding:--spacing(3)]"`, not `style="--padding: --spacing(3)"`. A dynamic value is the exception.
- For a dynamic value, set a CSS variable in `style` and read it from a class: `class="w-(--progress)" style="--progress: 72%"`, not `style="width: 72%"`. Name the variable for what it holds.

## Component Patterns

### Avoiding Utility Inheritance

Don't add utilities to parents that you override in children:

```html
<!-- ❌ Avoid this pattern -->
<div class="text-center">
    <h1>Centered Heading</h1>
    <div class="text-left">Left-aligned content</div>
</div>

<!-- ✅ Better approach -->
<div>
    <h1 class="text-center">Centered Heading</h1>
    <div>Left-aligned content</div>
</div>
```

### Component Extraction

- Extract repeated patterns into framework components, not CSS classes
- Keep utility classes in templates/JSX
- Use data attributes for complex state-based styling

Canonicalizing class lists with `@tailwindcss/cli canonicalize`: [references/canonicalize-class-lists.md](references/canonicalize-class-lists.md).

Writing a CSS file — nesting, `@utility`, `@variant`, `@custom-variant`: [references/css-best-practices.md](references/css-best-practices.md).
