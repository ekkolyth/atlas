# Working with CSS Variables

## Accessing Theme Values

Tailwind CSS v4 exposes all theme values as CSS variables:

```css
/* Access colors, and other theme values */
.custom-element {
    background: var(--color-red-500);
    border-radius: var(--radius-lg);
}
```

## The `--spacing()` Function

Use the dedicated `--spacing()` function for spacing calculations:

```css
.custom-class {
    margin-top: calc(100vh - --spacing(16));
}
```

## Extending theme values

Use CSS to extend theme values:

```css
@import "tailwindcss";

@theme {
    --color-mint-500: oklch(0.72 0.11 178);
}
```

```html
<div class="bg-mint-500">
    <!-- ... -->
</div>
```
