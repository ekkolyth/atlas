# CLI colors

## What and why

The `atlas` CLI (`cli/`, Rust, `console` 0.16 + `dialoguer` 0.12 + `clap` 4) colors only part of its output today: the `installed <tag>` line is green, agent labels use their own colors (`release.rs:46` `agent_style`), and everything else in the report is dim. The agent picker, `upgrade`, the `atlas: …` error line, `nothing selected`, and `--help` have no deliberate styling. Warnings are dim, so they look exactly like ordinary notes (`install.rs:154`, `init.rs:149`).

Goal: one consistent color scheme across every line the CLI prints, including the interactive picker. Wording stays exactly as it is, and color still switches off cleanly when it should.

## Behavior to check against

Color direction: **semantic colors plus an atlas accent**. Green, yellow, and red mean status. Teal is the CLI's own voice.

| Role | Style | Used for |
|---|---|---|
| accent | 256-color 79 (teal) | picker prompt (bold), picker cursor `>` and checked `[x]`, selected values after confirm, version tags (bold) |
| success | ANSI green | the word `installed`, the whole `already up to date (…)` line |
| warning | ANSI yellow | every string in a report's `warnings` list (install and init) |
| error | ANSI red, bold, checks stderr's color support | the `atlas:` prefix on the error line; the message after it stays plain |
| muted | dim | report destinations and notes, `removed … (retired)`, `nothing selected`, the old version and `(from …)` in `upgrade`, unchecked picker rows, the picker hint |
| agent | unchanged 256-color per agent, bold | `[claude]`, `[codex]`, … |

Per surface, with colors on:

- **Picker** (`release.rs:74`): `agents to install` in accent bold, then ` (space to toggle, enter to confirm)` muted, then `:`. Rows keep today's glyphs, styled per state:

| checked | on cursor | renders as |
|---|---|---|
| yes | yes | `>` accent, `[x]` accent, name bold |
| yes | no | two spaces, `[x]` accent, name plain |
| no | yes | `>` accent, `[ ]` plain, name bold |
| no | no | the whole row `  [ ] name` muted | After confirming, the summary line is the prompt and hint as above, then `: `, then the chosen names in accent, separated by `, `.
- **Install / init report**: `installed` in success, the tag in accent bold. Agent label rows are unchanged. Notes (destinations, local-layer note, creds note, `removed … (retired)`) stay muted. Warnings become warning yellow.
- **Upgrade**: `<old>` muted, ` → ` plain, `<new>` accent bold, ` (from ekkolyth/atlas)` muted. `already up to date (<tag>)` is entirely success.
- **`nothing selected`**: muted.
- **Errors**: `atlas:` in error style, followed by the plain message.
- **`--help`**: the `Commands:` and `Options:` headers in accent bold. `Usage:` stays at clap's default, because clap uses the same style for the `Usage:` line in its error output, which is out of scope. Everything else stays at clap's defaults.

With colors off (`NO_COLOR`, `CLICOLOR=0`, piped output, or `console::set_colors_enabled(false)`), every line is byte-for-byte what it is today. This includes the picker, which must render exactly like dialoguer's default `SimpleTheme`.

## Caller usage

```rust
// install.rs / init.rs report_lines
lines.push(format!("{} {}", theme::success().apply_to("installed"), theme::accent().bold().apply_to(tag)));
lines.push(format!("{indent}{}", theme::warning().apply_to(warning)));
lines.push(format!("{indent}{}", theme::muted().apply_to(local_note)));
lines.push(format!("  {}{padding}   {}", theme::agent(*agent).apply_to(label), theme::muted().apply_to(destinations)));

// lib.rs
#[command(name = "atlas", version, about = "Atlas CLI", styles = theme::HELP)]
eprintln!("{} {error}", theme::error().apply_to("atlas:"));

// release.rs prompt_agents
dialoguer::MultiSelect::with_theme(&theme::Picker { hint: "space to toggle, enter to confirm" })
    .with_prompt("agents to install")

// upgrade.rs
println!("{} → {} {}", theme::muted().apply_to(&installed), theme::accent().bold().apply_to(&latest), theme::muted().apply_to(format!("(from {REPO})")));
println!("{}", theme::success().apply_to(format!("already up to date ({latest})")));
```

## Architecture

New module `cli/src/theme.rs`, declared in `lib.rs`. It's the only file that names a color.

```rust
const ACCENT: u8 = 79;                       // the one place teal is named
pub(crate) fn accent() -> console::Style;   // Style::new().color256(ACCENT)
pub(crate) fn success() -> console::Style;  // .green()
pub(crate) fn warning() -> console::Style;  // .yellow()
pub(crate) fn error() -> console::Style;    // .red().bold().for_stderr()
pub(crate) fn muted() -> console::Style;    // .dim()
pub(crate) fn agent(agent: Agent) -> console::Style; // moved verbatim from release::agent_style

pub(crate) struct Picker { pub hint: &'static str }
impl dialoguer::theme::Theme for Picker { /* see below */ }

pub(crate) const HELP: clap::builder::Styles; // Styles::styled().header(bold + Ansi256Color(ACCENT))
```

- Role functions return a fresh `console::Style`. Callers chain modifiers on top (`accent().bold()`).
- `agent_style` moves out of `release.rs`. Its two callers (`install.rs:138`, `init.rs:127`) switch to `theme::agent`, and the imports it leaves unused go.
- `Picker` overrides three `Theme` methods: `format_multi_select_prompt`, `format_multi_select_prompt_item`, and `format_multi_select_prompt_selection`. Everything else uses the trait defaults. dialoguer draws on stderr, so every style inside `Picker` is built with `.for_stderr()`. `hint` keeps the copy at the call site, while the theme decides how it's styled. Rendered text is `{prompt} ({hint}):`, which is identical to today's single prompt string.
- `HELP` is a `const`, built from `clap::builder::styling::{Styles, Style, Color, Ansi256Color}` (all usable in `const`). Clap styles with `anstyle`, not `console`, but both take a `u8` color, so `accent()` and `HELP` share the `ACCENT` const and teal is named exactly once.

Data flow is unchanged. Each command still builds its lines and prints them, and only the styles applied to each piece change.

## Errors

No new failure paths. `error()` uses `.for_stderr()`, so `atlas … 2>log` writes no escape codes even when stdout is a terminal. `console` already handles `NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE`, and non-terminal output (`console-0.16.7/src/unix_term.rs:30`, `utils.rs:17`), and clap's styled output does the same through `anstream`.

## Testing

`console::set_colors_enabled` is a single global switch, and existing tests set it to `false` (`init.rs:205`, `:248`; `install.rs:265`, `:543`). No new test may set it to `true`, because that would race with those tests.

- **`theme.rs` unit tests** force styling per role with `Style::force_styling(true)` and assert the escape sequence: accent `38;5;79`, success `32`, warning `33`, error `31` plus bold `1`, muted `2`. One test per role, so changing teal fails one obvious test.
- **Picker glyph parity**, colors off: render `format_multi_select_prompt_item` for all four checked × active combinations and assert `> [x] claude`, `  [x] claude`, `> [ ] claude`, `  [ ] claude`. Also render the prompt and selection lines and assert `agents to install (space to toggle, enter to confirm):` and `agents to install (space to toggle, enter to confirm): claude, codex`.
- **Help**: `Cli::command().render_help().ansi().to_string()` carries `38;5;79` on both the `Commands:` and `Options:` headers. `StyledStr::ansi` renders the styles whatever the terminal supports, so no global switch is involved.
- **Existing `report_lines` tests** keep their plain-text assertions unchanged. They are the proof that wording didn't change.

## Verification

1. In `cli/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (the CI gate in `.github/workflows/test.yml`).
2. Real output: `cargo run -- --help`, and `cargo run -- upgrade` (it hits the network; either result line is fine). Capture `cargo run -- install` through `script -q` so the picker gets a real terminal, then check its escape codes against the table above. Check that `NO_COLOR=1 cargo run -- --help` writes no escape codes.
3. The user runs `atlas install` once in their own terminal to confirm teal reads well with their theme.

Add a changeset in `.changeset/`, a patch for `@ekkolyth/atlas`, in the style of `download-without-gh.md`.

## Decisions already settled

- **Direction:** semantic colors plus an accent, chosen over semantic-only and over a quiet bold/dim scheme.
- **Accent:** fixed 256-color 79 (teal), chosen over adaptive ANSI cyan or magenta and over violet 141. We accept that teal washes out somewhat on light terminal themes in exchange for the same shade everywhere, matching how agent colors already work. The user said "fine for now", so the single definition in `theme.rs` is what keeps changing it cheap.
- **Picker:** a small custom `Theme` keeping `> [x]` glyphs, chosen over dialoguer's `ColorfulTheme`. `ColorfulTheme` draws no cursor glyph in multi-select (`colorful.rs:295`) and swaps in `?`, `✔`, and `⬚` (`colorful.rs:60`, `:72–73`), which would change the picker's shape. We accept about 3 trait methods to maintain in exchange for an unchanged layout.
- **Structure:** one role module, chosen over inline styles at each call site. Inlining would repeat color 79 in about 8 places, which matters for an accent the user flagged as provisional.
- **Warnings vs notes:** every entry in a report's `warnings` list gets the warning style. That includes informational ones like `credentials moved from .claude/atlas/credentials` (`swap.rs:113`). We accept that in exchange for not reclassifying the `warnings` lists, which is out of scope.

## Model gate

Not applicable. Only human-facing terminal text changes. No consumer parses `atlas` stdout: the references outside `cli/` are docs and skill prose (`src/scripts/check-drift.ts:74`, `content/skills/atlas-migrate/SKILL.md:10`). `~/.atlas.config.json` and its contract sample `cli/tests/testdata/contracts/atlas-config.json` are untouched. The user agreed during design.

## Out of scope

- Any wording change, new glyphs, icons, or symbols beyond today's `>` / `[x]` / `→`.
- Reclassifying which strings count as warnings vs notes.
- Changing agent label colors.
- Light/dark terminal detection or adaptive palettes.
- A `--color` flag or any new environment variable.
- Styling clap help beyond section headers, and styling clap's own error output.
- Progress spinners or any new output.
