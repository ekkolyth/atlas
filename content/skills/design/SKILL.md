---
name: design
description: "[atlas] use when building, restyling, or reviewing UI — pages, sections, components, responsive layout, dark mode"
---

# Design

Design rules for building UI with Tailwind. Use it for new pages, sections, and components, for restyling existing UI, for making a desktop layout work on small screens, for adding dark mode, and for extracting repeated UI into components.

The shipped `core/frontend/` rules win over any reference here: `typography.md` for sizes and weights, `style.md` for color tokens. Tailwind utility rules, including the authoring conventions, live in the `tailwind` skill. Load it before writing class names.

## Load contract

Before writing UI code, read the index below and load every reference that could apply. Load too many rather than too few. Count indirect matches: heading-group rules apply to a hero, landing-page rules apply to every section of a page, surface rules apply to dashboard cards and list items.

## References

- [Avatars](references/avatars.md) — profile photos, user thumbnails, overlapping groups
- [Badges](references/badges.md) — badges, tags, pills, chips, status indicators with icons
- [Border radius](references/border-radius.md) — concentric radii on nested elements, image radii
- [Buttons](references/buttons.md) — primary and secondary buttons, sizing, icon buttons, touch targets
- [Colors](references/colors.md) — brand and neutral color choices
- [Components](references/components.md) — extracting repeated UI into components, class merging, form control components
- [Copywriting](references/copywriting.md) — punctuation, headings, taglines, list items
- [Custom fonts](references/custom-fonts.md) — loading fonts, registering them in `@theme`
- [Dark mode](references/dark-mode.md) — dark theme styling, contrast, cards, shadows, images, SVG
- [Dashboards](references/dashboards.md) — stat grids, KPI and metric cards, admin panels
- [Description lists](references/description-lists.md) — `<dl>` term and detail styling
- [Feature lists](references/feature-lists.md) — feature grids and benefit lists
- [Flexbox layout](references/flexbox-layout.md) — `min-w-0`, `shrink-0`, fluid versus fixed children
- [Font recommendations](references/font-recommendations.md) — open when the user wants help choosing fonts
- [Footers](references/footers.md) — footer logos, links, social icons
- [Form controls](references/form-controls.md) — inputs, selects, checkboxes, radios, toggles, search and checkout forms
- [General](references/general.md) — markup and root-element rules that apply to every component
- [Headers](references/headers.md) — site headers, logos, navbar actions
- [Heading groups](references/heading-groups.md) — headline, subheadline, and eyebrow of marketing sections
- [Icons](references/icons.md) — icon sourcing, sizing, alignment with text
- [Images](references/images.md) — photos, thumbnails, screenshots, image edges
- [Interactivity](references/interactivity.md) — hover states, transitions on clickable versus static elements
- [Landing pages](references/landing-pages.md) — consistency rules across every section of a page
- [Login pages](references/login-pages.md) — sign-in and sign-up page backgrounds
- [Logo clouds](references/logo-clouds.md) — logo grids and trust bars
- [Navigation](references/navigation.md) — sidebar, header, mobile menu, tabs, active states
- [Pagination](references/pagination.md) — page links and previous/next controls
- [Placeholder content](references/placeholder-content.md) — logos, avatars, screenshots, and names when real content is missing
- [Pricing cards](references/pricing-cards.md) — tiers, emphasized plans, button alignment
- [Prose content](references/prose-content.md) — styling raw HTML from markdown or a CMS
- [Responsive design](references/responsive-design.md) — breakpoints, container queries, and the audit order for adapting a layout to small screens
- [Section layout](references/section-layout.md) — alignment, width constraints, stacked sections
- [Shadows](references/shadows.md) — shadows and their border pairing
- [Surfaces](references/surfaces.md) — cards, wells, dividers, and white space
- [SVG](references/svg.md) — inline SVG markup and color
- [Tables](references/tables.md) — data tables and their responsive wrapper
- [Team sections](references/team-sections.md) — team grids and people galleries
- [Testimonials](references/testimonials.md) — quotes, attribution, social proof
- [Typography](references/typography.md) — weights, headings, text width, the Inter default
- [UI checks](references/ui-checks.md) — R1–R7: primitives, overrides, cursors, raw colors, off-scale values, faded tokens. Always load it.

## When a reference conflicts with the user's input

A reference marked **ask the user** means the user's input conflicts with a design rule. Don't override the user and don't follow the request silently. Instead:

1. Ask through your harness's question tool, or in chat if it has none.
2. Say what the rule recommends and why the input doesn't fit.
3. Offer a concrete alternative, such as a rewritten line of copy or a different layout.
4. Wait for the answer before you continue.

Do this even when the conflict feels minor.

## 1. Inspect

Read the request, the target files, and the project's UI conventions: framework, component library, theme tokens, icon library, class-merge helper, and the sections already on the page.

Read the source of every primitive from the component library that the change will use or could replace: the element it renders and the visual utilities it owns.

**Done when** you can name each of those, or have confirmed the project has none, and you know each primitive's element and owned utilities.

## 2. Load

Read this skill's index and open every reference that could apply, plus the `tailwind` skill.

**Done when** every applicable reference is read and you can list them.

## 3. Build

Write the UI with the project's own components, tokens, and Tailwind conventions. Reuse an existing component before writing a new one. Use the project's semantic color tokens rather than palette colors.

Then run each writer's check in [references/ui-checks.md](references/ui-checks.md) against the new code. A shape no primitive covers is the user's call: stop and ask rather than inventing a primitive. When reviewing a diff instead of building, run the same checks against it and report each failure with its R-ID and `path:line`.

**Done when** every rule in the loaded references and every UI check holds for the new code, or you asked the user about the ones that conflict with their input.

## 4. Check breakpoints and dark mode

Check narrow, medium, and desktop widths. If the project supports dark mode, check light and dark. List for the user every raster image that needs a dark variant; don't generate them.

**Done when** each width and each mode has been checked, and any raster images are listed.

## 5. Run the project's checks

Run the project's formatter, linter, typecheck, and tests, taken from its package scripts.

**Done when** every check you ran exits 0.
