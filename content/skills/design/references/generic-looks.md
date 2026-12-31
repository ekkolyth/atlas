# Generic looks

Looks that mark a page as made from a template, and what to build in their place. Load this file on every build. Each look below is a default to avoid: build it only when the user asks for it or the supplied content calls for it. The one exception is the label above a heading, which is banned.

## Page structure

- **A grid of identical cards, each an icon, a heading, and a line of text.** Lay features out as a plain list without cards, following [Feature lists](feature-lists.md), and let the content decide the layout: a feature with a screenshot gets more room than one with a sentence. Cards are for the cases in [Surfaces](surfaces.md).
- **A card inside a card.** Keep one level of card. Separate content inside it with white space, a divider, or a well, as [Surfaces](surfaces.md) describes.
- **A hero built from one big number, a small label, and a row of supporting stats.** Open with what the product does, following [First screen](first-screen.md). Show a number only when the user supplied it, and place it beside the thing it measures.
- **Section numbers such as 01, 02, 03.** Number items only when the order is information, such as the steps of a procedure. A section that could move without loss gets a heading and no number.
- **A modal for a task that could happen in place.** Edit inline, open a disclosure, or use a page. A dialog is for a task that must interrupt the user or needs their full attention, such as confirming a deletion.
- **A label above a heading (an eyebrow or kicker). Banned.** Write the heading alone. When the label says something the heading doesn't, move that into the heading or the subheadline. **Ask the user** if they request one; see the conflict rule in `SKILL.md`.

## Surface

- **Gradient text.** Set text in one solid token, such as `text-foreground`. Make a word stand out with size or weight, inside the scale in the shipped `core/frontend/typography.md` rule.
- **Glass and blur used as decoration.** Use an opaque surface token such as `bg-background` or `bg-card`. Add `backdrop-blur-*` only when the user asks for it.
- **A colored bar down one side of a rounded box**, whether drawn as a one-sided border, an inset shadow, or a pseudo-element, in any color or state. Mark the box with a full `border`, a muted background, or a leading icon or text label.
- **A hard offset shadow with no blur.** Use the soft shadow and `ring-1` pairing in [Shadows](shadows.md).
- **A colored glow around an element.** A shadow has an offset and a soft blur and takes no hue. See [Shadows](shadows.md), and remove it in dark mode.
- **Sparklines and progress rings with no real data behind them.** Show the value as text. Draw a chart only for real data, following [Charts](charts.md) and [Dashboards](dashboards.md).
- **A striped or grid background with nothing under it.** Use the plain `bg-background`. A grid belongs under something measured or placed on it: a canvas, a map, an editor.

## Type and icons

- **Monospace used to look technical.** Use the project's UI font. Monospace is for code, for values that must line up in columns, and for measurements.
- **Italics used as an accent in a heading.** Set the whole heading in one style. Use italics in running text for the reasons prose uses them, such as the title of a work.
- **An emoji or unicode glyph standing in for an icon.** Import the icon from the project's icon library, following [Icons](icons.md). [Copywriting](copywriting.md) keeps emoji out of text.
- **Decorative arrows and badges.** Write the plain label. Keep an arrow only where it shows direction in a control, and a badge only where it reports a real status, following [Badges](badges.md).

## Color

- **Purple chosen because it is the usual preset.** Use the project's theme tokens. When a new palette is needed, follow [Colors](colors.md).
- **Neon accents.** Use the theme's primary token for the accent, and spend it on the primary action and the current selection.
- **Light or dark chosen by habit for the kind of product.** Use the mode the project already has. A project with both follows the operating system setting, as [Dark mode](dark-mode.md) describes. Light-only or dark-only on a new project is the user's call.
