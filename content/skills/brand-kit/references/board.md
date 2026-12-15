# Identity board

The structure of the `brand-kit` board. Change it only when the user explicitly asks for a different structure.

## Structure

- One full-document HTML page, 3840 × 2160 CSS px, 16:9 landscape.
- Three full-height vertical columns with clean gutters:
    - Left, 40%: page mockup 1.
    - Middle, 40%: page mockup 2.
    - Right, 20%: the rail.
- The two mockups dominate and read as large, inspectable website pages. The rail is quieter but legible at full size.
- Keep the mockups spacious, with clear margins, open section rhythm, and enough negative space that the board doesn't feel busy.
- No extra panels, page thumbnails, floating device mockups, moodboard imagery, standalone logo explorations, component inventories, callout overlays, or decorative filler. No separate design-system board.

## Page mockups

Both are substantial, public-facing marketing pages with generous spacing and restrained density. A web app, desktop app, mobile app, SaaS product, marketplace, or other software product gets a marketing site. The app's own UI appears only as a framed screenshot inside a page, never as the board's subject.

**Mockup 1** defaults to the homepage and is the clearest expression of the marketing promise.

- Primary navigation with a logo, wordmark, or brand mark.
- A strong hero and a primary call to action.
- Enough content below the hero to show section pacing.
- For software, a prominent embedded product screenshot, device frame, or interface crop.

**Mockup 2** defaults to a supporting page with a different content pattern from the homepage, such as pricing, booking, signup, product or service detail, collection, editorial, comparison, case study, checkout, search results, or a form- or table-led page. Reuse the homepage's logo or mark in the page chrome. When the user names pages, use those instead.

For each page, decide:

- Page type and purpose.
- Layout structure, hierarchy, key components, and copy tone.
- Where the logo or mark sits, as a real site would place it.
- Grid and composition, type scale, navigation, calls to action, and the components the page needs.
- Spacing: wide margins, clear gutters, fewer simultaneous blocks, calm pacing.
- One distinctive composition idea: asymmetry, overlap, a strict grid, dense utility, editorial pacing, diagonal flow, or immersive media.

## Theme

The board follows the design-under-review exception in `../../canvas/SKILL.md` §5. It defines its palette and fonts as custom properties under a `--brand-` prefix, never under a name canvas's injected `:root` theme also defines, and loads its own fonts.

## Art direction

Pick one bold, concept-appropriate direction, such as brutally minimal, maximalist, retro-futuristic, organic, luxury, playful, editorial, brutalist, art deco, soft, or industrial. Define:

- Purpose: what visitors should understand, trust, and do.
- Tone: three to five strong adjectives.
- The one visual, typographic, material, or page-structure idea someone would remember.
- Intensity: maximalist systems can be rich; refined systems rely on restraint, proportion, and precision. Keep the whitespace either way.

Avoid:

- Inter, Roboto, Arial, system fonts, or other overused neutral type unless requested.
- Purple-blue gradients on white, generic glassmorphism, bland SaaS dashboards, default rounded cards, cookie-cutter layouts, and decoration unrelated to the brand.
- Cramped layouts, busy collages, overfilled sections, dense rows of tiny cards, and excessive annotations.
- Reusing one concept's typefaces or palette in another.

## Rail

The rail documents only values that are hard to recover from the mockups: fonts and color values.

- **Typography:** the display, body, and UI, label, or mono typeface names. Add a hierarchy, casing, weight, or pairing note only when it helps.
- **Color:** dominant colors separated from supporting colors, each with the exact hex value used in the mockups and a short role label such as background, foreground, primary, surface, border, signal, or accent.
- **Hierarchy:** dominant colors are larger swatches or bars, grouped as the main palette. Supporting and accent colors are small chips.
- Short labels, large type, clear spacing, no dense captions.

The rail never holds:

- A logo, wordmark, lockup, or logo notes.
- Spacing scales, border radius, grid specs, motion notes, component inventories or states, icon notes, or shadow specs.
- Slogans, positioning paragraphs, mood words, or any text that doesn't document the typography or color used in the mockups.
