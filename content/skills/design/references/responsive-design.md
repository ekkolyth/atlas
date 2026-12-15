# Responsive design

Mobile, tablet, and desktop breakpoints, container queries, overflow, wrapping, and cramped narrow viewports. Rules for specific parts live in their own references: [Navigation](navigation.md), [Tables](tables.md), [Form controls](form-controls.md), [Flexbox layout](flexbox-layout.md), [Surfaces](surfaces.md), [Heading groups](heading-groups.md).

## Audit order

When adapting an existing desktop UI, work in this order:

1. Read the desktop layout and find overflow, wrapping, clipping, cramped areas, desktop-only navigation, tables, forms, pagination, stat grids, and divider-separated layouts.
2. Fix the page shell, then navigation, then text and forms, then overflow, then component patterns.
3. Write mobile-first classes with breakpoint changes.
4. Use container queries when layout depends on the space a component has.

**Done when** the UI works at narrow, medium, and desktop widths.

## Rules

- Every layout adapts from mobile to desktop. Use `sm:`, `md:`, and `lg:` classes to change grid columns, spacing, sizes, and visibility.
- Multi-column desktop layouts (sidebars, secondary navigation, filter panels) collapse to one column on small screens. Use a mobile menu, a disclosure, or another compact pattern instead of shrinking columns.
- Make form controls, icons, badges, and buttons larger on mobile and scale them down at `sm:`. Write the mobile size as the default and the desktop size with `sm:`: `size-5 sm:size-4`, `py-2.5 sm:py-1.5`. Body text isn't part of this: it stays `text-base` at every width, and h1s never get bigger on mobile.
- Use container queries (`@container`) for anything whose layout depends on available space rather than the viewport: dashboard widgets, feature cards, pricing tiers, testimonial grids.
- Put the `@container` element as close to the responsive content as you can, ideally a direct wrapper around the items and never a page-level container.

## Check

- Check narrow, medium, and desktop widths.
- Confirm a mobile navigation menu exists and the desktop navigation is hidden below `lg`.
- Confirm tables, tabs, pagination, form controls, stat grids, and divider-separated grids behave on narrow screens.
- Run the project's formatter, linter, typecheck, and tests.
