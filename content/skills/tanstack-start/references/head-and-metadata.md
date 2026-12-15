# Head and metadata

The `head` option on a route sets `<title>`, `<meta>`, `<link>`, and
`<script>`. A parent's `head` applies to children unless overridden, so set the
broadest reasonable values at the layout `route.tsx` and override per leaf.

```tsx
export const Route = createFileRoute('/posts/$postId')({
    loader: ({ params }) => fetchPost(params.postId),
    head: ({ loaderData, params }) => ({
        meta: [
            { title: loaderData.title },
            { property: 'og:title', content: loaderData.title },
            { name: 'twitter:card', content: 'summary_large_image' },
        ],
        links: [
            { rel: 'canonical', href: `https://example.com/p/${params.postId}` },
        ],
    }),
    component: PostPage,
})
```

`head` receives `loaderData` and `params`, which is what makes dynamic titles
and canonical URLs a one-liner. Structured data goes in the `scripts` array as
`type: 'application/ld+json'`.

None of it renders unless `<HeadContent />` sits inside `<head>` in the root
shell, with `<Scripts />` at the end of `<body>`.
