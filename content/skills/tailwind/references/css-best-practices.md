# CSS Best Practices

## Nesting Guidelines

- Use nesting when styling both parent and children
- Avoid empty parent selectors

```css
/* ✅ Good nesting - parent has styles */
.card {
    padding: --spacing(4);

    > .card-title {
        font-weight: bold;
    }
}

/* ❌ Avoid empty parents */
ul {
    > li {
        /* Parent has no styles */
    }
}
```

## Custom Utilities and Variants

- Define a reusable style with `@utility my-utility { … }`, not a `.my-utility` selector, so every variant works with it: `hover:my-utility`, `lg:my-utility`.
- Define a utility that takes an argument with `@utility my-utility-* { … }`, reading the argument with `--value()` and `--modifier()`.
- Inside an `@utility`, apply an existing variant with `@variant the-variant { … }`. Don't write the media query or selector by hand.
- When no built-in variant covers the case, define one with `@custom-variant`.
- Never nest `@utility` inside another at-rule such as `@media` or `@supports`. Put the at-rule inside the `@utility` block.
