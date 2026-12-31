---
name: design
description: "[atlas] use when building, restyling, or reviewing UI — web or native screens, components, layout, motion, copy, charts"
---

# Design

Design rules for building UI: web with Tailwind, and native iOS and Android screens. Use it for new pages, screens, sections, and components, for restyling existing UI, for making a desktop layout work on small screens, for adding dark mode, and for extracting repeated UI into components.

The shipped `core/frontend/` rules win over any reference here: `typography.md` for sizes and weights, `style.md` for color tokens. On a native screen, a rule the project has for mobile components wins too. Tailwind utility rules, including the authoring conventions, live in the `tailwind` skill. Load it before writing class names.

To judge whether a finished screen works for the people using it, use the `ux-critique` skill. It reports findings and this skill makes the fixes.

## Surface kinds

The references use four words for what a page is for. The kind is set per page, so a tool's landing page is marketing and its settings page is app.

- **app** — business apps, dashboards, and tools: someone working through a task.
- **marketing** — landing, pricing, sign-up, and product pages: someone deciding whether to act.
- **docs** — documentation and articles: someone reading.
- **showcase** — portfolios and galleries: someone looking at the work.

## Defaults and pivots

The default look is calm and minimal on every surface: neutral color with one accent, Inter, a shadow with `ring-1` on elevated surfaces, and the operating system's light or dark theme. Some references describe another option under a **Pivot** heading, and the restyle references and the catalog go further.

- Use a pivot only when the user asks for it, when the project's atlas records it, or in a mockup that shows the user options.
- When the user settles on a pivot for the project, record it as an atlas `context/` decision with `/atlas-init context`, so the next session builds to it.
- A shipped `core/frontend/` rule still holds after a pivot: theme tokens only, the named type scale, no raw colors.

## Load contract

Before writing UI code, read the index below and load every reference that could apply, except the ones the index marks as opened on request. Load too many rather than too few. Count indirect matches: heading-group rules apply to a hero, landing-page rules apply to every section of a page, surface rules apply to dashboard cards and list items.

## References

### Always

- [UI checks](references/ui-checks.md) — R1–R7: primitives, overrides, cursors, raw colors, off-scale values, faded tokens
- [Generic looks](references/generic-looks.md) — the looks that mark a page as template-made, and what to build instead

### By what you are building

- [Accessibility](references/accessibility.md) — contrast, keyboard focus, semantic markup, names, zoom
- [Avatars](references/avatars.md) — profile photos, user thumbnails, overlapping groups
- [Badges](references/badges.md) — badges, tags, pills, chips, status indicators with icons
- [Border radius](references/border-radius.md) — concentric radii on nested elements, image radii
- [Buttons](references/buttons.md) — primary and secondary buttons, sizing, icon buttons, touch targets
- [Charts](references/charts.md) — which chart fits which data, labels, legends, series colors
- [Colors](references/colors.md) — brand and neutral color choices, the calm default, the pivot to more color
- [Components](references/components.md) — extracting repeated UI into components, class merging, form control components
- [Copywriting](references/copywriting.md) — punctuation, labels, errors, empty states, never inventing a claim
- [Copy tells](references/copy-tells.md) — the patterns that make marketing copy read as model-written. Open it for any marketing text you write.
- [Copy method](references/copy-method.md), [Copy voices](references/copy-voices.md), [Copy moves](references/copy-moves.md) — writing a marketing page's copy from scratch
- [Custom fonts](references/custom-fonts.md) — loading fonts, registering them in `@theme`
- [Dark mode](references/dark-mode.md) — dark theme styling, contrast, cards, shadows, images, SVG
- [Dashboards](references/dashboards.md) — stat grids, KPI and metric cards, admin panels
- [Description lists](references/description-lists.md) — `<dl>` term and detail styling
- [Feature lists](references/feature-lists.md) — feature grids and benefit lists
- [First screen](references/first-screen.md) — what the first screen of a new page must do, per surface kind
- [Flexbox layout](references/flexbox-layout.md) — `min-w-0`, `shrink-0`, fluid versus fixed children
- [Font recommendations](references/font-recommendations.md) — open when the user wants help choosing fonts
- [Footers](references/footers.md) — footer logos, links, social icons
- [Form controls](references/form-controls.md) — inputs, selects, checkboxes, radios, toggles, search and checkout forms
- [General](references/general.md) — markup and root-element rules that apply to every component
- [Headers](references/headers.md) — site headers, logos, navbar actions
- [Heading groups](references/heading-groups.md) — headline and subheadline of marketing sections
- [Icons](references/icons.md) — icon sourcing, sizing, alignment with text
- [Images](references/images.md) — photos, thumbnails, screenshots, image edges
- [Interactivity](references/interactivity.md) — hover states, transitions on clickable versus static elements
- [Landing pages](references/landing-pages.md) — consistency rules across every section of a page
- [Login pages](references/login-pages.md) — sign-in and sign-up page backgrounds
- [Logo clouds](references/logo-clouds.md) — logo grids and trust bars
- [Motion](references/motion.md) — what may move, how long, and the reduced-motion path
- [Navigation](references/navigation.md) — sidebar, header, mobile menu, tabs, active states
- [Pagination](references/pagination.md) — page links and previous/next controls
- [Performance](references/performance.md) — images, fonts, layout shift, long lists, render cost
- [Placeholder content](references/placeholder-content.md) — logos, avatars, screenshots, and names when real content is missing
- [Pricing cards](references/pricing-cards.md) — tiers, emphasized plans, button alignment
- [Prose content](references/prose-content.md) — styling raw HTML from markdown or a CMS
- [Responsive design](references/responsive-design.md) — breakpoints, container queries, and the audit order for adapting a layout to small screens
- [Section layout](references/section-layout.md) — alignment, width constraints, stacked sections
- [Shadows](references/shadows.md) — shadows and their border pairing, the pivot to shadow only or border only
- [States](references/states.md) — component states, empty states, long and missing content
- [Surfaces](references/surfaces.md) — cards, wells, dividers, and white space
- [SVG](references/svg.md) — inline SVG markup and color
- [Tables](references/tables.md) — data tables and their responsive wrapper
- [Team sections](references/team-sections.md) — team grids and people galleries
- [Testimonials](references/testimonials.md) — quotes, attribution, social proof
- [Typography](references/typography.md) — weights, headings, text width, the Inter default

### Native screens

Open these only when the target is a native iOS or Android screen.

- [iOS](references/ios.md) — layout, safe areas, text scaling, system controls on iPhone and iPad
- [Android](references/android.md) — Material structure and theming, text scaling, predictive back
- [Mobile navigation](references/mobile-navigation.md) — tabs, back, sheets, gestures, tablets, on both platforms

### Opened on request

Open one of these only when the user asks for what it covers.

- [Catalog](references/catalog.md) — lookup tables of styles, palettes, font pairings, and landing layouts for options and mockups, searched with `atlas design search <words>`
- [Bolder](references/bolder.md) — a section that looks flat next to its neighbors
- [Quieter](references/quieter.md) — a design that is too loud
- [Simpler](references/simpler.md) — removing what a screen doesn't need
- [Personality](references/personality.md) — character at first use, success, waiting, and error recovery
- [Polish](references/polish.md) — the last pass before shipping
- [Advanced effects](references/advanced-effects.md) — one part pushed with heavier browser capabilities

## When a reference conflicts with the user's input

A reference marked **ask the user** means the user's input conflicts with a design rule. Don't override the user and don't follow the request silently. Instead:

1. Ask through your harness's question tool, or in chat if it has none.
2. Say what the rule recommends and why the input doesn't fit.
3. Offer a concrete alternative, such as a rewritten line of copy or a different layout.
4. Wait for the answer before you continue.

Do this even when the conflict feels minor.

## 1. Inspect

Read the request, the target files, and the project's UI conventions: framework, component library, theme tokens, icon library, class-merge helper, and the sections already on the page.

Name the surface kind of the page you are changing. Search the project's atlas for recorded design pivots with the `atlas-recall` skill.

When the project already has a look, build to it: its tokens, fonts, spacing, and components, even where a reference here would choose differently. A reference decides only what the project hasn't.

Read the source of every primitive from the component library that the change will use or could replace: the element it renders and the visual utilities it owns.

**Done when** you can name each of those, or have confirmed the project has none, you know each primitive's element and owned utilities, and you can state the surface kind and any recorded pivot.

## 2. Load

Read this skill's index and open every reference that could apply, plus the `tailwind` skill. Both references under Always are part of every build.

**Done when** every applicable reference is read and you can list them.

## 3. Build

Write the UI with the project's own components, tokens, and Tailwind conventions. Reuse an existing component before writing a new one. Use the project's semantic color tokens rather than palette colors.

For a new page, settle what the first screen holds with [First screen](references/first-screen.md) before building the rest. After writing marketing copy into an HTML or text file, run `atlas design copy-check <file>` and fix what it counts, by [Copy tells](references/copy-tells.md).

Then run each writer's check in [references/ui-checks.md](references/ui-checks.md) against the new code. A shape no primitive covers is the user's call: stop and ask rather than inventing a primitive. When reviewing a diff instead of building, run the same checks against it and report each failure with its R-ID and `path:line`.

**Done when** every rule in the loaded references and every UI check holds for the new code, or you asked the user about the ones that conflict with their input.

## 4. Check breakpoints and dark mode

Check narrow, medium, and desktop widths. If the project supports dark mode, check light and dark. On a native screen, check the smallest and largest device sizes the project supports, and the largest text size. List for the user every raster image that needs a dark variant; don't generate them.

**Done when** each width and each mode has been checked, and any raster images are listed.

## 5. Run the project's checks

Run the project's formatter, linter, typecheck, and tests, taken from its package scripts.

**Done when** every check you ran exits 0.
