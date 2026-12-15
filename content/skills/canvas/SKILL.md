---
name: canvas
description: "[atlas] use when something is clearer shown than told — mockups, diagrams, comparisons, or HTML a skill renders"
---

# canvas

Shows mockups, diagrams, and comparisons in the user's browser. A tool, not a mode: once the user accepts it, it is available for questions that benefit from a visual, not for every question.

The server watches a folder of HTML files and serves the newest one. The user's clicks are recorded to a file you read on your next turn. Classes, event format, and file naming are in [`references/screens.md`](references/screens.md).

## 1. Decide whether to show or tell

Decide per question, not per session. The test: would the user understand this better by seeing it than reading it?

**Show in the browser** when the content itself is visual:

- UI mockups: wireframes, layouts, navigation structures, component designs
- Architecture diagrams: system components, data flow, relationship maps
- Side-by-side visual comparisons: two layouts, two color schemes, two design directions
- Design polish: look and feel, spacing, visual hierarchy
- Spatial relationships: state machines, flowcharts, entity relationships rendered as diagrams

**Tell in the terminal** when the content is text or tabular:

- Requirements and scope questions: "what does X mean?", "which features are in scope?"
- Conceptual A/B/C choices between approaches described in words
- Tradeoff lists: pros/cons, comparison tables
- Technical decisions: API design, data modeling, approach selection
- Clarifying questions where the answer is words, not a visual preference

A question about a UI topic is not automatically a visual question. "What kind of wizard do you want?" is conceptual: use the terminal. "Which of these wizard layouts feels right?" is visual: use the browser.

**Done when** the question is classified as show or tell. A tell question goes to the terminal and the rest of this skill does not apply to it.

## 2. Offer it

Offer just in time, never upfront. Wait for the first question that is clearer shown than told, then send the offer as its own message, with nothing else alongside it:

> This next part is easier to show than tell. Want me to put mockups and diagrams in front of you as we go? If you're on a different machine, tell me and I'll make it reachable from there.

Then wait. On refusal, continue text-only and don't offer again unless the user brings it up. If no visual question ever arises, never offer it.

**Done when** the user has accepted, or has declined and you are continuing text-only.

## 3. Start the server

1. Resolve the project root: `git rev-parse --show-toplevel`. Canvas needs a git repository, because every session is saved under its `.agents/logs/` and the port and key under its `.agents/state/canvas/`. Outside one, the start script exits with an error.
2. Pick the run name `<YYYY-MM-DD-slug>`. A calling skill passes its own run name so its screens land beside its other files. Run directly as `/canvas`, the skill is `canvas`.
3. Run the server by the platform notes below. `--project-dir`, `--skill`, and `--run` are always required, and every invocation starts its own session:

    ```bash
    ../canvas/scripts/start-server.sh \
      --project-dir <git root> --skill <calling skill> --run <YYYY-MM-DD-slug> --open
    ```

    It prints one JSON line:

    ```json
    {"type":"server-started","port":52341,"url":"http://localhost:52341/?key=ab12…","screen_dir":"<git root>/.agents/logs/<skill>/<run>/canvas/content","state_dir":"<git root>/.agents/logs/<skill>/<run>/canvas/state"}
    ```

4. Save `screen_dir` and `state_dir`. If you didn't capture stdout, read `<state_dir>/server-info`.
5. Give the user the complete `url`, including `?key=…`. The server rejects any request without the key, so never strip the query string and never hand out a bare `http://host:port`. After the first load the browser remembers the key in a cookie.

`--open` opens the browser when you push the first screen. Share the URL anyway: headless and remote setups don't auto-open.

The run folder persists, and `.agents/` is already gitignored. Starting again with the same `--skill` and `--run` reuses the folder and stops the previous server first. A server another run or skill started is never reused.

**Launching by platform**

- **Claude Code:** the default works, because the script backgrounds the server itself. On Windows the script switches to foreground mode, which blocks the tool call. Use `run_in_background: true` on the Bash call so the server survives across turns, then read `<state_dir>/server-info` next turn.
- **Codex:** Codex reaps background processes. The script detects `CODEX_CI` and switches to foreground mode. Run it normally.
- **Gemini CLI:** add `--foreground` and set `is_background: true` on the shell tool call.
- **Copilot CLI:** add `--foreground` and start it through the bash tool with `mode: "async"`. Keep the returned `shellId` for `read_bash` and `stop_bash`.
- **Other environments:** the server must keep running across turns. If your environment reaps detached processes, use `--foreground` and your platform's background execution.

**When the user is on another machine**

1. Ask what address that machine uses to reach this one. Never guess it.
2. Restart with `--host 0.0.0.0 --url-host <that address>` added to the command above. `--url-host` only sets the hostname printed in the URL.
3. Give the user the new URL.

If the URL is unreachable in a containerized setup, the same `--host 0.0.0.0` restart applies.

**Done when** the user has the complete URL and you hold `screen_dir` and `state_dir`.

## 4. Run the loop

1. **Check the server is alive** before you mention the URL or push a screen. `<state_dir>/server-info` must exist and `<state_dir>/server-stopped` must not. If it stopped, run the start command again with the same `--skill` and `--run`. It reuses the port, so the user's open tab reconnects on its own after a "paused" overlay, and no new URL is needed. The server exits after 4 hours idle, configurable with `--idle-timeout-minutes`.
2. **Write the screen** as a new file in `screen_dir` with your file-creation tool. Never use `cat` or a heredoc, which dump noise into the terminal. Use a semantic filename, never reuse one, and expect the server to serve the newest.
3. **Tell the user what to expect and end your turn.** Repeat the URL every step, give a one-line summary of what's on screen, and ask them to respond in the terminal, clicking to select if they like.
4. **On your next turn**, read `<state_dir>/events` if it exists. It holds their clicks as JSON lines. Merge it with their terminal text: the terminal message is primary, and the events add structure.
5. **Iterate or advance.** If feedback changes the current screen, write a new file such as `layout-v2.html`. Move to the next question only once the current one is settled.
6. **Clear the screen when the conversation returns to the terminal.** Push a waiting screen so the user isn't staring at a resolved choice:

    ```html
    <div style="display:flex;align-items:center;justify-content:center;min-height:60vh">
        <p class="subtitle">Continuing in terminal...</p>
    </div>
    ```

    Name it `waiting.html`, then `waiting-2.html`, and so on.

**Done when** the question that opened the browser is settled and the screen shows either the settled result or the waiting screen.

## 5. Write full-document screens with the atlas theme

A fragment inherits the whole frame. A full document starting with `<!DOCTYPE` or `<html` is served as-is, with the helper script and `../canvas/scripts/browser-theme.css` injected. You own its structure, so don't define another page theme. Use the theme's `--font-sans`, `--font-mono`, palette, radius, and focus tokens.

To show the brand, use the `atlas-brand`, `atlas-mark`, and `atlas-wordmark` classes with the compass SVG primitive documented in `../canvas/scripts/browser-theme.css`. Copy the primitive exactly rather than redrawing it.

The exception is a screen that presents a design under review, such as a brand-kit board. It keeps its own palette and fonts, defined under its own custom-property prefix so canvas's injected `:root` tokens can't override them, and it is exempt from the "use only the theme's tokens" rule.

**Done when** a full-document screen uses only the theme's tokens and brand classes.

## 6. Stop the server

```bash
../canvas/scripts/stop-server.sh <session_dir>
```

Stop only a session this run started; never stop one another skill or the user started. `<session_dir>` is the parent of `screen_dir`. The script never deletes the session folder: files under `.agents/logs/` stay for later reference.

**Done when** the script reports `stopped`, `not_running`, or `stale_pid`. `failed` is the error case.
