# Params, search, and loader data

Everything comes off the `Route` object, fully typed:

```tsx
export const Route = createFileRoute('/models/$modelId/')({
    loader: async ({ params, context }) => ({
        model: await context.queryClient.ensureQueryData(
            modelQuery(params.modelId),
        ),
    }),
    component: ModelPage,
})

function ModelPage() {
    const { modelId } = Route.useParams()
    const { model } = Route.useLoaderData()
}
```

**Search params get a schema, not a hand-rolled parser.** `validateSearch`
accepts a Standard Schema directly — no wrapper function, and no throwing
`.parse` call at the route:

```tsx
export const Route = createFileRoute('/videos/')({
    validateSearch: videoSearchSchema, // zod / valibot / arktype / effect
    component: VideosPage,
})

const { q, tag } = Route.useSearch()
```

The schema types `Route.useSearch()` *and* every `navigate({ search })` call
against it. For search state that should survive navigation or drop out of the
URL at its default value, use the `search.middlewares` array —
`retainSearchParams` and `stripSearchParams` — rather than threading it by
hand.

Dynamic segments arrive URL-encoded: `decodeURIComponent` where the value is
displayed or compared, `encodeURIComponent` again when navigating back after a
rename. Reach for a catch-all only when the URL shape is genuinely open-ended,
never to dodge defining real routes.

Where a param feeds a branded id type, a narrow `as` at the call site is
justified — the URL gives you `string` and the upstream contract guarantees the
format.
