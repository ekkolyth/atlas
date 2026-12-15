# HTML Report Format

The architecture review is a single, static HTML file in the canvas `screen_dir`. It is an atlas browser surface, not a generic dashboard: quiet canvas, near-black report chrome, high-signal diagrams, and editorial spacing. It adds no application code or state of its own beyond Tailwind and Mermaid's rendering; canvas injects its own helper script.

## Shared browser theme

The canvas server injects `../canvas/scripts/browser-theme.css` into every full-document screen, so the report does not inline or link it. Its font delivery, Satoshi prose role, Atkinson Hyperlegible Mono schematic role, palette, radii, focus ring, compass mark, and atlas wordmark are already defined there. Read the file to see the tokens and the `atlas-brand` primitive.

Tailwind and Mermaid are the only report-level CDN resources; do not add a page framework, image service, analytics, or a Dream runtime. Add only the small report-specific CSS layer in the `<style>` block.

## Scaffold

```html
<!doctype html>
<html lang="en">
    <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <title>Architecture review — {{repo name}}</title>
        <script src="https://cdn.tailwindcss.com"></script>
        <script type="module">
            import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs'
            mermaid.initialize({
                startOnLoad: true,
                theme: 'base',
                securityLevel: 'loose',
                themeVariables: {
                    primaryColor: 'var(--card)',
                    primaryTextColor: 'var(--foreground)',
                    primaryBorderColor: 'var(--border)',
                    lineColor: 'var(--foreground)',
                    tertiaryColor: 'var(--muted)',
                    fontFamily: 'var(--font-sans)',
                },
            })
        </script>
        <style>
            * { box-sizing: border-box; }
            body {
              min-width: 20rem;
              margin: 0;
              background: var(--background);
              color: var(--foreground);
              font-family: var(--font-sans);
              font-size: 1rem;
              line-height: 1.55;
            }
            .report-shell { width: min(100% - 2rem, 76rem); margin: 0 auto; }
            .report-chrome {
              background: var(--sidebar);
              color: var(--sidebar-foreground);
            }
            .report-chrome .atlas-brand { color: var(--sidebar-foreground); }
            .report-card {
              overflow: hidden;
              border: 1px solid var(--border);
              border-radius: var(--radius-lg);
              background: var(--card);
              box-shadow: 0 1px 2px color-mix(in oklab, var(--foreground) 8%, transparent);
            }
            .diagram-panel {
              position: relative;
              min-width: 0;
              border: 1px solid var(--border);
              border-radius: var(--radius-md);
              background: var(--muted);
              padding: 1rem;
            }
            .diagram-label, .file-path, .recommendation-badge, .legend-item {
              font-family: var(--font-mono);
              font-size: 0.75rem;
              letter-spacing: 0.04em;
            }
            .mermaid svg .nodeLabel, .mermaid svg .edgeLabel, .mermaid svg .label {
              font-family: var(--font-mono);
            }
            .diagram-label { color: var(--muted-foreground); text-transform: uppercase; }
            .file-path { display: block; color: var(--muted-foreground); overflow-wrap: anywhere; }
            .recommendation-badge {
              display: inline-flex;
              align-items: center;
              min-height: 1.625rem;
              padding: 0.125rem 0.5rem;
              border: 1px solid var(--border);
              border-radius: 999px;
            }
            .strength-strong { background: color-mix(in oklab, var(--success) 18%, var(--card)); color: var(--success); }
            .strength-worth-exploring { background: color-mix(in oklab, var(--warning) 18%, var(--card)); color: color-mix(in oklab, var(--warning) 78%, var(--foreground)); }
            .strength-speculative { background: var(--muted); color: var(--muted-foreground); }
            .leak { color: var(--destructive); stroke: var(--destructive); }
            .seam { stroke-dasharray: 4 4; }
            .deep-module { border: 2px solid var(--foreground); background: var(--primary); color: var(--primary-foreground); }
            .adr-callout { border-left: 3px solid var(--warning); background: color-mix(in oklab, var(--warning) 13%, var(--card)); }
            @media (max-width: 44rem) {
              .report-shell { width: min(100% - 1.25rem, 76rem); }
              .before-after { grid-template-columns: 1fr; }
            }
        </style>
    </head>
    <body>
        <header class="report-chrome">
            <div
                class="report-shell flex flex-wrap items-center justify-between gap-4 px-1 py-5"
            >
                <div class="atlas-brand">
                    <svg
                        class="atlas-mark"
                        viewBox="0 0 24 24"
                        aria-hidden="true"
                    >
                        <path
                            d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"
                        />
                        <circle cx="12" cy="12" r="10" />
                    </svg>
                    <span class="atlas-wordmark">atlas</span>
                </div>
                <div
                    class="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm"
                >
                    <span>Architecture review</span>
                    <span>{{repo name}}</span><span>{{date}}</span>
                </div>
            </div>
        </header>
        <main class="report-shell space-y-10 py-10">
            <section
                class="flex flex-wrap gap-x-5 gap-y-2 text-sm"
                aria-label="Diagram legend"
            >
                ...
            </section>
            <section id="candidates" class="space-y-8">...</section>
            <section id="top-recommendation">...</section>
        </main>
    </body>
</html>
```

## Header

The dark chrome carries the compass mark and the atlas wordmark, repository name, and date. Under it, show only a compact legend: solid box = module, dashed line = seam, destructive arrow = leakage, thick dark box = deep module. Skip the introductory paragraph and begin the report with candidates.

## Candidate card

The diagrams carry the weight. Prose is sparse, plain, and uses the glossary terms from `/codebase-design` without ceremony. Each candidate is one `<article class="report-card">`:

- **Title** — short, names the deepening (for example, "Collapse the Order intake pipeline").
- **Badge row** — recommendation strength (`Strong`, `Worth exploring`, or `Speculative`) and its dependency category (`in-process`, `local-substitutable`, `ports & adapters`, `mock`). Use `recommendation-badge`; semantic success and warning tokens distinguish strength without a new palette.
- **Files** — a `<code class="file-path">` list. Paths, badges, labels, and diagram annotations use Atkinson Hyperlegible Mono.
- **Before / After diagram** — the centrepiece: `<div class="before-after grid gap-4 md:grid-cols-2">`. It becomes one column on narrow screens and has no fixed height.
- **Problem** — one sentence. What hurts.
- **Solution** — one sentence. What changes.
- **Wins** — bullets, six words or fewer each. For example, "Tests hit one interface", "Pricing logic stops leaking", "Delete 4 shallow modules".
- **ADR callout** — only when relevant, one line in `adr-callout`.

No paragraphs of explanation. If the diagram needs a paragraph to be understood, redraw the diagram.

## Diagram patterns

Pick the pattern that fits the candidate. Mix them. Keep all annotation labels schematic through `diagram-label`; let the shared theme determine their type and color.

### Mermaid graph

Use a Mermaid `flowchart` or `graph` when the point is “X calls Y calls Z, and look at the mess.” Wrap it in `diagram-panel`; style leakage with the destructive token and the deep module with the primary token.

```html
<div class="diagram-panel">
    <pre class="mermaid">
    flowchart LR
      A[Order intake module] --> B[Order validator]
      B --> C[Order repository]
      C -.leak.-> D[Pricing adapter]
      classDef leak stroke:var(--destructive),stroke-width:2px;
      classDef deep fill:var(--primary),color:var(--primary-foreground),stroke:var(--foreground),stroke-width:3px;
      class C,D leak
  </pre
    >
</div>
```

### Hand-built boxes-and-arrows

Use bordered `<div>` modules and inline SVG arrows inside a relative `diagram-panel` when Mermaid's layout fights the story. Use `deep-module` for the consolidated responsibility and `.seam` for a seam. Do not use a fixed diagram height; diagrams grow with their content.

### Cross-section

Stack horizontal bands to show a call crossing shallow modules. Before: several thin bands doing little. After: one deep module owning the consolidated responsibility.

### Mass diagram

Show interface and implementation rectangles for each module. Before: interface nearly as tall as implementation. After: interface is compact while implementation absorbs the complexity.

### Call-graph collapse

Before: a tree of function calls as nested boxes. After: the tree collapsed into one deep module with internal calls faded in the muted token.

## Style guidance

- Lead with the shared theme. Use `var(--background)`, `var(--card)`, `var(--border)`, `var(--success)`, `var(--warning)`, and `var(--destructive)` for report-specific details rather than fixed colors.
- Keep the canvas calm and cards legible; color is reserved for strength, warnings, and leakage.
- Generous whitespace, a 16px minimum body size, and a compact near-black header make the report feel editorial rather than like application chrome.
- The only scripts are the Tailwind CDN and Mermaid ESM import. The report adds no WebSocket, command palette, or client state of its own; canvas injects its helper.

## Top recommendation section

One larger `report-card`: candidate name, one sentence on why, and an anchor to its card. That is all.

## Tone

Plain English, concise — but the architectural nouns and verbs come straight from `/codebase-design`.

**Use exactly:** module, interface, implementation, depth, deep, shallow, seam, adapter, leverage, locality.

**Never substitute:** component, service, unit (for module) · API, signature (for interface) · boundary (for seam) · layer, wrapper (for module, when you mean module).

**Phrasings that fit the style:**

- "Order intake module is shallow — interface nearly matches the implementation."
- "Pricing leaks across the seam."
- "Deepen: one interface, one place to test."
- "Two adapters justify the seam: HTTP in prod, in-memory in tests."

**Wins bullets** name the gain in glossary terms: _"locality: bugs concentrate in one module"_, _"leverage: one interface, N call sites"_, _"interface shrinks; implementation absorbs the wrappers"_. Do not write _"easier to maintain"_ or _"cleaner code"_ — those terms are not in the glossary and do not earn their place.
