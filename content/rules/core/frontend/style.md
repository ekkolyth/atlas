---
description: "Minimal UI — semantic text colors, no hardcoded hex."
applyTo: "**/*.tsx"
---

# UI / Design

- Minimal, calm UI is the default on every surface.
- A project can pivot to a louder look. The pivot is a decision the user makes and the project's atlas records; the `design` skill's references describe the options. Without a recorded pivot or a direct request, stay calm.

## Text Colors

- Color comes from the design system's semantic text tokens — named for role (default/primary, muted/secondary, destructive), never for hue.
- On a shadcn-style Tailwind theme those are `text-foreground`, `text-muted-foreground`, `text-destructive`. They are the theme's utilities, not stock Tailwind: an unknown class emits no CSS and no error, so read the theme before assuming a token exists. `text-primary` is for links and CTAs. Where the design system names them differently, use its names — the project's local rules pin them.
- The default token is fine — and often necessary — on standard elements (`div`, `span`, `p`, headings).
- Don't hardcode `text-white`, `text-black`, or raw hex/rgb values.
- Don't override the foreground on a component that already sets its own color (Button, Badge, and their equivalents) unless intentional.
