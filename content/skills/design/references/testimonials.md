# Testimonials

Customer quotes, reviews, social proof sections, testimonial cards, and attribution.

- Hang the quote punctuation: `relative before:absolute before:inline before:-translate-x-full before:content-['\201C'] after:inline after:content-['\201D']`.
- Bottom-align the avatars and names across equal-height cards. Put `flex flex-col justify-between` on each card, with the quote content and the attribution in their own wrapper elements.
- Never put whitespace around the quote inside its `<p>`. Write `<p>The quote text</p>`, not `<p> The quote text </p>`, which breaks the hanging punctuation.
- Follow [Avatars](avatars.md) and [Placeholder content](placeholder-content.md) for testimonial photos.
