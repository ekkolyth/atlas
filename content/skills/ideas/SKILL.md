---
name: ideas
description: "[atlas] use when comparing two to four UI variants live in the app and picking one with the canvas picker"
---

# Ideas

Compares two to four variants of a UI decision inside the running app. The variants live in the real source files, a toolbar from canvas switches between them in the browser, and the user picks in chat by option label.

Use it when the user wants to see and choose between several UI implementations. A single definitive implementation, concept work, and non-UI variation don't need it.

## 1. Reset earlier rounds

1. Use the currently visible UI as the baseline.
2. Remove artifacts from earlier rounds: unselected branches, stale `hidden` attributes, and picker wrappers or attributes you no longer need.
3. Keep one picker script tag if the user is still comparing. Remove only duplicates.

**Done when** every area has one clean implementation and at most one picker script tag remains.

## 2. Define the decision points

1. Give each decision a human-readable label, such as `Hero style` or `Pricing layout`.
2. Reuse the existing option labels when the variants already have names.
3. When the current implementation is one of the options, it is the first option and its label ends in `(current)`, such as `Minimal (current)`.

**Done when** every decision has a label and two to four option labels.

## 3. Write the variants

Write all variants in the existing source files, never in a standalone preview file. Mark each decision with the picker markup:

```tsx
<div data-canvas-pick="Hero style" className="contents">
  <div data-canvas-option="Minimal (current)" className="contents">…</div>
  <div data-canvas-option="Bold" className="contents" hidden>…</div>
</div>
```

- The wrapper carries `data-canvas-pick="<decision label>"`. Each variant carries `data-canvas-option="<option label>"`.
- Both carry the Tailwind `contents` class, so the wrappers don't affect layout. In plain HTML, write `class="contents"`.
- Exactly one option is visible. Every other option carries `hidden`.

**Done when** every decision has a wrapper, every variant has an option marker, and exactly one option per decision is visible.

## 4. Load the picker

Do this once, after the variants are in place.

1. Start this invocation's own canvas session per `../canvas/SKILL.md` with `--skill ideas` and a run name `<YYYY-MM-DD-slug>`, without `--open`, and read `<state_dir>/server-info`. Push no screens: the user previews their own app, so give them the app's URL, not canvas's.
2. Inject `http://<url_host>:<port>/picker.js` once in the root layout, using `url_host` and `port` from `server-info`. The picker needs no key.
3. Use the framework's own script API, never a script in a leaf component:
    - Next.js: `next/script` in the root layout. A plain `<script>` in JSX can fail to run until a full refresh in dev.
    - TanStack: the `scripts` array returned from `head` in `createRootRoute`, in `src/routes/__root.tsx`.
    - Nuxt: `useHead` in the root `app.vue` or a layout such as `layouts/default.vue`.
    - Vite: `index.html` in the project root, right before `</body>`.
    - Laravel: `resources/views/layouts/app.blade.php`, right before `</body>`.
    - Anything else: a plain `<script>` once in the shared root layout, right before `</body>`.

    ```tsx
    import Script from 'next/script'

    export default function RootLayout({ children }: { children: React.ReactNode }) {
      return (
        <html lang="en">
          <body>
            {children}
            <Script src="http://<url_host>:<port>/picker.js" />
          </body>
        </html>
      )
    }
    ```

4. Keep the injection idempotent: never add a second script tag. If `url_host` or `port` in `server-info` differ from the existing tag, update that tag in place.

5. When this run's canvas stops, whether at the end of the run or because the session is gone, remove the picker script tag from the app.

The picker only switches variants in the browser and sends no events.

**Done when** the root layout has exactly one picker script tag pointing at this run's canvas, and the user has the app URL to preview.

## 5. Ask for the pick

1. Ask one question per decision, using the option labels from the markup, through the harness question prompt where there is one (`list-nesting.md`), otherwise in chat. Keep `(current)` on the current option and list it first.
2. Leave room for the user's own answer.
3. If the user reports no toolbar, or the app is served over https from a non-localhost host (the browser blocks the http picker as mixed content), or the picker can't load for another reason (CSP, offline, or a remote machine canvas isn't reachable from), skip the preview and ask the same question in chat by option label, with a line describing each option.

**Done when** the user has named an option, or their own variant, for every decision.

## 6. Finalize

1. Keep only the picked variants. Delete the unpicked ones, the picker wrapper attributes, and any `hidden` attributes or empty wrappers that existed only for the picker.
2. Delete temporary comments and suppressions that existed only for variant scaffolding.
3. Remove the picker script usage first, then the script-related imports it orphaned, in one file update, so no save leaves an unresolved reference.
4. If the user wants another round, keep the one picker script tag and go back to step 1. Otherwise remove the picker script. Stop this run's canvas session per `../canvas/SKILL.md`.

**Done when**, unless another round is starting:

- No `data-canvas-pick`, `data-canvas-option`, or `picker.js` reference remains.
- Desktop and mobile layouts both render.
- No duplicate `id` attributes or broken semantics remain in the surviving markup.
- The project's lint, typecheck, and tests pass where they exist.
