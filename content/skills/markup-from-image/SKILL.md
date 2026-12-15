---
name: markup-from-image
description: "[atlas] use when turning a screenshot, mockup, or wireframe into semantic unstyled HTML or JSX"
---

# Markup From Image

Turns a UI image into semantic, unstyled HTML or JSX as a scaffold before styling. The image can be a screenshot, Figma export, mockup, or wireframe, and the result is either inserted into a file or returned as one snippet.

It is not for building or styling a finished UI, refactoring or componentizing existing code, recreating an image as an asset, or extracting text from non-UI images.

## Workflow

1. **Read the request.** Inspect the source image and find the output format, target file, insertion location, and source scope (`full page`, `page section`, `component`, or `embedded media`).

    **Done when** all four are known. If the user wants repository edits and gave no clear insertion target, ask one focused question before editing.

2. **Read the target.** Inspect the target file or the surrounding component before inserting markup.

    **Done when** you know the syntax (HTML or JSX) and what surrounds the insertion point.

3. **Map the image.** Identify landmarks and content groups: headers, navigation, main content, sections, articles, asides, footers, headings, lists, forms, tables, buttons, links, media, and embedded app or interface screenshots.

    **Done when** every visible group has a native element chosen for it.

4. **Draft one block.** Write one contiguous unstyled markup block in the target syntax. Use existing project components only when the user names them or asks for reuse; read their API first and keep them inline in the block. The block is a scaffold, not a finished implementation. Follow these rules:

    **Structure**

    - Use semantic HTML first: `header`, `nav`, `main`, `section`, `article`, `aside`, `footer`, heading levels, `ul`/`ol`, `dl`, `table`, `form`, `label`, `button`, and `a` where they match the image. Skip ARIA roles when native HTML already carries the semantics.
    - Give every `<section>` a kebab-case `id` based on its content or purpose, such as `id="hero"`, `id="features"`, or `id="pricing"`.
    - Pick the source scope from the prompt wording, the requested file or component name, and the insertion target. `hero.jsx`, `pricing-card.jsx`, `feature-section.jsx`, or "insert this section" mean a section or component unless the user asks for a full page. When the scope is still ambiguous, take the narrowest visible one.
    - Use page-level `<main>` only for full-page output. Use page-level `<header>` and `<footer>` only when the visible content is clearly a site-wide header or footer, not because it is the first or last band in a crop.
    - Keep everything in one block. Create no components, helper functions, data arrays, maps, slots, or partials. Write repeated UI as semantic lists, description lists, table rows, fieldsets, or repeated inline markup.
    - Interpret the image conservatively. Add no sections, copy, data, or behavior that is not visible or requested.

    **No styling**

    - Add no `class`, `className`, `style`, Tailwind utilities, styling props, layout wrappers, decorative wrappers, colors, spacing, responsiveness, or presentational attributes. The one exception is the dimensions of a placeholder icon `<svg>`.
    - Pass no styling props or classes to a component the user asked for, unless they explicitly ask for that component API.

    **Copy**

    - Keep the visible copy from the image. Use short placeholder copy only when text is unreadable.
    - Write copy in normal written casing. Casing transforms belong in CSS, so never keep all-caps, small-caps, or all-lowercase styling in the text. Keep real acronyms and brand capitalization.

    **Controls and links**

    - Use `<a href="#">` for navigation, destinations, page and route changes, downloads, external links, and button-looking CTAs such as "Get started", "Learn more", "View details", "Pricing", "Sign in", or "Sign up" that do not submit a form. Every `<a>` has an `href`; use `#` when the real destination is unknown.
    - Use `<button type="button">` only for same-page actions that mutate, toggle, open, close, dismiss, or control visible UI state. Use `<button type="submit">` only for visible form-submission controls. Never use a `<button>` just because the image styles a link like one.
    - Pair each form control with a visible `label` when the image shows one, give a control with no visible label an `aria-label`, and group related controls in `fieldset` with `legend`.

    **Media**

    - Draw each icon as a 20px by 20px `<svg>` with `role="img"` and a comment naming its inferred meaning. Add no `<title>`, and never use `<img>` for an icon.
    - Treat app screenshots, UI mockups, interface previews, dashboards, charts, maps, code editors, device screens, browser windows, and product screenshots as media. Represent them with a placeholder image element, never by recreating their internal UI as markup.
    - Represent meaningful images, logos, avatars, screenshots, and thumbnails with placeholder media elements. Use empty `alt` text only for decorative or unidentified imagery.

    **Done when** the block follows every rule above.

5. **Insert or return.** Insert the block at the requested location, or return it as one standalone block when the user asks for a snippet only.

    **Done when** the block sits at the requested insertion location, or is returned as one block for a snippet-only request, and the project's formatting, lint, typecheck, and tests pass where they exist.
