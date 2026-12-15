# Diagrams

Reach for a `mermaid` block when a **relationship, hierarchy, flow, or sequence** is materially easier to see than to read. A single-source-of-truth relationship between three artifacts is a diagram; a two-step process is a sentence.

- Prose first. A diagram that restates a sentence costs more than it gives.
- One idea per diagram. Two overlaid relationships read as neither.
- `caption` says what the reader should take away, not what the diagram is.
- Keep the source small — a dozen nodes is already near the limit of what helps.
- Never put a click action or embedded HTML in a diagram. Rendering is sandboxed and strips them; a diagram that depends on one silently loses its meaning.

## A diagram must never show Mermaid's default styling

Diagrams are themed from the app's own tokens so they read as part of the page and follow dark mode. Anything that falls back to Mermaid's stock palette — light fills, near-black strokes, `trebuchet ms` — is a defect, not a variation. Two rules keep it that way:

**Use only the seven themed diagram types.**

`flowchart`, `sequenceDiagram`, `classDiagram`, `stateDiagram-v2`, `erDiagram`, `xychart-beta`, `pie`.

Every other type — `gantt`, `journey`, `gitGraph`, `mindmap`, `timeline`, `quadrantChart`, `sankey`, `block`, `C4Context`, `requirementDiagram` — renders unthemed: pale boxes and black text on a dark background. If a lesson genuinely needs one, theme it first (add a section to `mermaidThemeCSS`, cover it in the section sweep and the cascade guard) rather than shipping the stock look.

**Never write `note for X` in a class diagram.**

Mermaid draws that note with an inline `style="fill:#fff5ad !important"`. Inline `!important` is the top of the author cascade, so no stylesheet can override it — the box renders hard yellow while the label text themes to near-white, which is unreadable in both modes. Sequence diagrams are unaffected: `Note over A,B` themes correctly and is fine to use.
