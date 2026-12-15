# Flexbox layout

Flex containers, flexible children, fixed-size icons and images, truncation, and sidebar layouts.

- Add `min-w-0` to a flex child that must shrink below its content size. A flex item defaults to `min-width: auto` and won't shrink past its content without it. This applies at every scale: a fluid content area beside a fixed-width sidebar, a truncated label in a row, a flexible input beside a fixed button.
- Add `shrink-0` to a flex child that must never shrink: icons, SVGs, images, logos, avatars, and anything that would look distorted compressed.
