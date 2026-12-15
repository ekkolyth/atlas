# CLI colors Implementation Plan

> **Executing this:** run it task-by-task with `/implement`. Steps use `- [ ]` checkboxes for tracking.

**Spec:** `.agents/atlas/docs/specs/2026-12-15-cli-colors.md`
**Goal:** One consistent color scheme (semantic colors plus a teal accent) across every line the `atlas` CLI prints, with wording unchanged and color still turning off cleanly.
**Architecture:** New `cli/src/theme.rs` is the only file that names a color: role functions returning `console::Style`, `agent` (moved from `release.rs`), a `Picker` dialoguer theme, and a `HELP` clap `Styles` const, with teal named once as `ACCENT`. Call sites in `install.rs`, `init.rs`, `release.rs`, `upgrade.rs`, `lib.rs` switch to roles.
**Tech stack:** Rust 2021; `console` 0.16.4, `dialoguer` 0.12.0, `clap` 4 / `clap_builder` 4.6.0 (versions as locked in `cli/Cargo.lock`; dependency sources under `~/.cargo/registry/src/*/`).

## Global constraints

- Wording of every printed line stays byte-for-byte identical with colors off.
- Accent is 256-color `79`, named once as `const ACCENT: u8 = 79;` in `theme.rs`. Status: success `.green()`, warning `.yellow()`, error `.red().bold().for_stderr()`, muted `.dim()`. Agent colors unchanged (173, 245, 117, 33, 25, 250, bold).
- Picker keeps `> [x]` / `  [ ]` glyphs; no `ColorfulTheme`.
- `--help`: only `Commands:` / `Options:` headers get the accent; `Usage:` stays at clap's default (clap shares that style with its error output, which is out of scope).
- No test may call `console::set_colors_enabled(true)` or `set_colors_enabled_stderr(true)`; existing tests set them `false` and run in parallel.
- No `#[allow(...)]` to silence a lint; every role is introduced in the task that first calls it from non-test code.
- No new dependency, no new flag or env var, no glyph or copy change.
- Comments follow `comment-style.md`: only a why, constraint, or bound.
- Gate per task, from `cli/`: `cargo fmt` (apply), then `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Line numbers below are as of the branch head before Task 1. Earlier tasks shift them, so locate edits by the function or string named, not by line alone.

## File map

| File | Action | Responsibility |
|---|---|---|
| `cli/src/theme.rs` | create | every color: `ACCENT`, roles, `agent`, `Picker`, `HELP`, and their unit tests |
| `cli/src/lib.rs` | modify | declare `mod theme`; apply `HELP`; style the `atlas:` error prefix |
| `cli/src/release.rs` | modify | drop `agent_style`; picker uses `theme::Picker` |
| `cli/src/install.rs` | modify | report and `nothing selected` use roles |
| `cli/src/init.rs` | modify | report and `nothing selected` use roles |
| `cli/src/upgrade.rs` | modify | both result lines use roles |
| `.changeset/cli-colors.md` | create | patch changeset |

---

### Task 1: Roles and `agent` in `theme.rs`, wired into the install/init reports

**Files:**
- Create: `cli/src/theme.rs`
- Modify: `cli/src/lib.rs` (module list, lines 3-11); `cli/src/release.rs` (remove `agent_style`, lines 46-57); `cli/src/install.rs` (import line 4, `nothing selected` line 32, `report_lines` lines 129-160); `cli/src/init.rs` (import line 3, `nothing selected` line 49, `report_lines` lines 110-157)

**Interfaces:**
- Consumes: `crate::swap::Agent` (existing enum: `Claude, Cursor, Opencode, Codex, Copilot, Zed`).
- Produces (in `theme.rs`):
  - `const ACCENT: u8 = 79;` (private)
  - `pub(crate) fn accent() -> console::Style`
  - `pub(crate) fn success() -> console::Style`
  - `pub(crate) fn warning() -> console::Style`
  - `pub(crate) fn muted() -> console::Style`
  - `pub(crate) fn agent(agent: Agent) -> console::Style`

**Green at end of task:** yes. Every role produced here has a non-test caller in this task.

- [ ] **Step 1: Write the failing tests** — proposed new code, `cli/src/theme.rs`. Declare it in `lib.rs` as `mod theme;` between `mod swap;` and `mod upgrade;`. `Style::force_styling(true)` (`console-0.16.4/src/utils.rs:405`) makes a style emit escapes regardless of the global switches, so these tests touch neither. console writes 256-colors as `\x1b[38;5;Nm` and basic colors as `\x1b[3Nm` (`utils.rs:802-806`).

```rust
#[cfg(test)]
mod tests {
    use super::{accent, agent, muted, success, warning};
    use crate::swap::Agent;

    fn render(style: console::Style) -> String {
        style.force_styling(true).apply_to("x").to_string()
    }

    #[test]
    fn accent_is_teal_79() {
        assert!(render(accent()).contains("\x1b[38;5;79m"));
    }

    #[test]
    fn success_is_green() {
        assert!(render(success()).contains("\x1b[32m"));
    }

    #[test]
    fn warning_is_yellow() {
        assert!(render(warning()).contains("\x1b[33m"));
    }

    #[test]
    fn muted_is_dim() {
        assert!(render(muted()).contains("\x1b[2m"));
    }

    #[test]
    fn agents_keep_their_colors() {
        assert!(render(agent(Agent::Claude)).contains("\x1b[38;5;173m"));
        assert!(render(agent(Agent::Zed)).contains("\x1b[38;5;250m"));
    }
}
```

- [ ] **Step 2: Run, watch it go red** — `cd cli && cargo test theme::` — expect compile FAIL with `E0432 unresolved imports super::accent …`.

- [ ] **Step 3: Implement the roles** — proposed new code, above the test module:

```rust
use crate::swap::Agent;

// teal; clap's help styles reuse it, so it is named only here
const ACCENT: u8 = 79;

pub(crate) fn accent() -> console::Style {
    console::Style::new().color256(ACCENT)
}

pub(crate) fn success() -> console::Style {
    console::Style::new().green()
}

pub(crate) fn warning() -> console::Style {
    console::Style::new().yellow()
}

pub(crate) fn muted() -> console::Style {
    console::Style::new().dim()
}
```

  Move `agent_style` (`release.rs:46-57`) into `theme.rs` verbatim, keeping its `// brand colors…` comment, and rename it `agent`. Delete it from `release.rs`.

- [ ] **Step 4: Wire `install.rs`**
  - Import: remove `agent_style` from `use crate::release::{…}` and add `use crate::theme;` after `use crate::swap::Agent;`.
  - `nothing selected` in `run_with_home`: `println!("{}", theme::muted().apply_to("nothing selected"));`
  - In `report_lines`, delete `let dim = console::Style::new().dim();`.
  - Header line: `format!("{} {}", theme::success().apply_to("installed"), theme::accent().bold().apply_to(tag))`.
  - `agent_style(*agent)` → `theme::agent(*agent)`.
  - The destinations list and the `removed {path} (retired)` line use `theme::muted()` where they used `dim`.
  - The `report.warnings` loop pushes `format!("{indent}{}", theme::warning().apply_to(warning))`.
- [ ] **Step 5: Wire `init.rs`**
  - Import: remove `agent_style` from `use crate::release::{…}` and add `use crate::theme;` after `use crate::swap::{…};`.
  - `nothing selected` in `run_with_root`: the same `println!` as step 4.
  - In `report_lines`, delete the `dim` binding.
  - Header line: the same as step 4.
  - `agent_style(*agent)` → `theme::agent(*agent)`.
  - Destinations, `local_note`, and the creds `note` use `theme::muted()`.
  - The `swap.warnings` loop pushes `format!("{indent}{}", theme::warning().apply_to(warning))`.
- [ ] **Step 6: Run, watch it pass** — `cd cli && cargo fmt && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Everything passes, including these tests left unchanged, which prove the wording didn't change:
  - `install.rs`: `report_lines_align_and_list_removals_once`, `a_harness_without_global_destinations_has_no_trailing_whitespace`.
  - `init.rs`: `report_lines_align_and_indent`, `report_lines_pad_to_selected_agents_only`.

  Which piece gets which color can't be asserted in-process without flipping the global switch. Task 4 step 3 checks it against real output.
- [ ] **Step 7: Commit** — via `/commit`.

---

### Task 2: `Picker` theme for the agent picker

**Files:**
- Modify: `cli/src/theme.rs` (add `Picker`, its private stderr style helpers, and tests); `cli/src/release.rs` (`prompt_agents`, lines 68-81 before Task 1)

**Interfaces:**
- Consumes: `accent()`, `muted()` from Task 1.
- Produces: `pub(crate) struct Picker { pub hint: &'static str }`, implementing `dialoguer::theme::Theme`.

**Green at end of task:** yes

Reference: the default `Theme` methods this must match with colors off are in `dialoguer-0.12.0/src/theme/mod.rs`:

- `:20-22`: `format_prompt` writes `{prompt}:`.
- `:133-135`: `format_multi_select_prompt` delegates to `format_prompt`.
- `:144-155`: the selection line writes `{prompt}: `, then the names joined by `, `.
- `:179-197`: each item writes `> [x]`, `  [x]`, `> [ ]`, or `  [ ]`, then a space and the text.

dialoguer draws on stderr, so each style the picker uses comes from one private helper set that applies `.for_stderr()`. `Picker` never calls a stdout role directly. Tests turn stderr colors off with `console::set_colors_enabled_stderr(false)`: when `cargo test` runs in a terminal, stderr is a TTY and would otherwise be colored.

- [ ] **Step 1: Write the failing tests** — append to `theme.rs`'s test module:

```rust
    use super::Picker;
    use dialoguer::theme::Theme;

    const PICKER: Picker = Picker {
        hint: "space to toggle, enter to confirm",
    };

    #[test]
    fn picker_rows_match_the_plain_theme_without_color() {
        console::set_colors_enabled_stderr(false);
        let row = |checked, active| {
            let mut out = String::new();
            PICKER
                .format_multi_select_prompt_item(&mut out, "claude", checked, active)
                .unwrap();
            out
        };
        assert_eq!(row(true, true), "> [x] claude");
        assert_eq!(row(true, false), "  [x] claude");
        assert_eq!(row(false, true), "> [ ] claude");
        assert_eq!(row(false, false), "  [ ] claude");
    }

    #[test]
    fn picker_prompt_and_selection_match_todays_text_without_color() {
        console::set_colors_enabled_stderr(false);
        let mut prompt = String::new();
        PICKER
            .format_multi_select_prompt(&mut prompt, "agents to install")
            .unwrap();
        assert_eq!(
            prompt,
            "agents to install (space to toggle, enter to confirm):"
        );

        let mut selection = String::new();
        PICKER
            .format_multi_select_prompt_selection(
                &mut selection,
                "agents to install",
                &["claude", "codex"],
            )
            .unwrap();
        assert_eq!(
            selection,
            "agents to install (space to toggle, enter to confirm): claude, codex"
        );
    }
```

- [ ] **Step 2: Run, watch it go red** — `cd cli && cargo test theme::` — expect compile FAIL with `E0432 unresolved import super::Picker`.

- [ ] **Step 3: Implement** — proposed new code in `theme.rs`. This follows the spec's per-state row table: a checked row off the cursor gets two plain spaces, not a styled space.

```rust
use std::fmt;

pub(crate) struct Picker {
    pub hint: &'static str,
}

// dialoguer renders on stderr, so the picker's colors follow stderr's support
fn picker_accent() -> console::Style {
    accent().for_stderr()
}

fn picker_muted() -> console::Style {
    muted().for_stderr()
}

fn picker_plain() -> console::Style {
    console::Style::new().for_stderr()
}

impl Picker {
    fn write_prompt(&self, f: &mut dyn fmt::Write, prompt: &str) -> fmt::Result {
        write!(
            f,
            "{} {}:",
            picker_accent().bold().apply_to(prompt),
            picker_muted().apply_to(format!("({})", self.hint))
        )
    }
}

impl dialoguer::theme::Theme for Picker {
    fn format_multi_select_prompt(&self, f: &mut dyn fmt::Write, prompt: &str) -> fmt::Result {
        self.write_prompt(f, prompt)
    }

    fn format_multi_select_prompt_selection(
        &self,
        f: &mut dyn fmt::Write,
        prompt: &str,
        selections: &[&str],
    ) -> fmt::Result {
        self.write_prompt(f, prompt)?;
        write!(f, " {}", picker_accent().apply_to(selections.join(", ")))
    }

    fn format_multi_select_prompt_item(
        &self,
        f: &mut dyn fmt::Write,
        text: &str,
        checked: bool,
        active: bool,
    ) -> fmt::Result {
        if !checked && !active {
            return write!(f, "{}", picker_muted().apply_to(format!("  [ ] {text}")));
        }
        let cursor = if active {
            picker_accent().apply_to(">").to_string()
        } else {
            " ".to_string()
        };
        let check = if checked {
            picker_accent().apply_to("[x]")
        } else {
            picker_plain().apply_to("[ ]")
        };
        let name = if active {
            picker_plain().bold().apply_to(text)
        } else {
            picker_plain().apply_to(text)
        };
        write!(f, "{cursor} {check} {name}")
    }
}
```

  In `release.rs` `prompt_agents`, replace `dialoguer::MultiSelect::new()` with `dialoguer::MultiSelect::with_theme(&theme::Picker { hint: "space to toggle, enter to confirm" })`. Change `.with_prompt("agents to install (space to toggle, enter to confirm)")` to `.with_prompt("agents to install")`. Add `use crate::theme;` after `use crate::swap::{Agent, ALL};`.

- [ ] **Step 4: Run, watch it pass** — `cd cli && cargo fmt && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

- [ ] **Step 5: Commit** — via `/commit`.

---

### Task 3: Error prefix, upgrade lines, and `--help` headers

**Files:**
- Modify: `cli/src/theme.rs` (add `error()`, `HELP`, and tests); `cli/src/lib.rs` (`#[command(...)]` on `Cli`, and the `eprintln!` in `run_cli`); `cli/src/upgrade.rs` (`run_with_target`'s two `println!`s)

**Interfaces:**
- Consumes:
  - `accent()`, `success()`, `muted()`, `ACCENT` from Task 1.
  - `crate::Cli`: an existing `pub struct` that derives `clap::Parser`, which provides `clap::CommandFactory`.
- Produces: `pub(crate) fn error() -> console::Style` and `pub(crate) const HELP: clap::builder::Styles`.

**Green at end of task:** yes

- [ ] **Step 1: Write the failing tests** — append to `theme.rs`'s test module. `StyledStr::ansi()` renders styles regardless of terminal support (`clap_builder-4.6.0/src/builder/styled_str.rs:35`). anstyle writes bold before the foreground color, so the teal escape sits immediately before the header text.

```rust
    use super::error;

    #[test]
    fn error_is_bold_red() {
        let rendered = render(error());
        assert!(rendered.contains("\x1b[31m"), "{rendered:?}");
        assert!(rendered.contains("\x1b[1m"), "{rendered:?}");
    }

    #[test]
    fn help_section_headers_use_the_accent_and_usage_does_not() {
        use clap::CommandFactory;
        let help = crate::Cli::command().render_help().ansi().to_string();
        assert!(help.contains("\x1b[38;5;79mCommands:"), "{help:?}");
        assert!(help.contains("\x1b[38;5;79mOptions:"), "{help:?}");
        assert!(!help.contains("\x1b[38;5;79mUsage:"), "{help:?}");
    }
```

- [ ] **Step 2: Run, watch it go red** — `cd cli && cargo test theme::` — expect compile FAIL with `E0432 unresolved import super::error`.

- [ ] **Step 3: Implement** — proposed new code in `theme.rs`. `Styles::styled`/`header` are `const fn` (`clap_builder-4.6.0/src/builder/styling.rs:52`, `:77`), as is anstyle's `Style::bold`/`fg_color`. `anstyle` isn't a direct dependency, so its types come through clap's re-export `clap::builder::styling`.

```rust
use clap::builder::styling::{Ansi256Color, Color, Style, Styles};

// the error line goes to stderr, so its color support is what counts
pub(crate) fn error() -> console::Style {
    console::Style::new().red().bold().for_stderr()
}

// usage keeps clap's default: clap reuses it for the Usage: line in its own errors
pub(crate) const HELP: Styles = Styles::styled().header(
    Style::new()
        .bold()
        .fg_color(Some(Color::Ansi256(Ansi256Color(ACCENT)))),
);
```

  In `lib.rs`:
  - Add `styles = theme::HELP` to the `#[command(...)]` attribute: `#[command(name = "atlas", version, about = "Atlas CLI", styles = theme::HELP)]`.
  - In `run_cli`: `eprintln!("{} {error}", theme::error().apply_to("atlas:"));`

  In `upgrade.rs`, add `use crate::theme;` after `use crate::releases::{Releases, REPO};`. Then, in `run_with_target`:
  - `println!("{}", theme::success().apply_to(format!("already up to date ({latest})")));`
  - `println!("{} → {} {}", theme::muted().apply_to(&installed), theme::accent().bold().apply_to(&latest), theme::muted().apply_to(format!("(from {REPO})")));`

- [ ] **Step 4: Run, watch it pass** — `cd cli && cargo fmt && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

- [ ] **Step 5: Commit** — via `/commit`.

---

### Task 4: Changeset and real-output verification

**Files:**
- Create: `.changeset/cli-colors.md`

**Interfaces:**
- Consumes: everything from Tasks 1–3.
- Produces: nothing.

**Green at end of task:** yes

- [ ] **Step 1: Write the changeset** — same frontmatter as `.changeset/download-without-gh.md`:

```markdown
---
"@ekkolyth/atlas": patch
---

The atlas CLI colors its output consistently: a teal accent for prompts, versions, and help headers, green for success, yellow for warnings, red for the error prefix, and a colored agent picker that keeps its `> [x]` layout
```

  Then, from the repo root: `bun run lint`.

- [ ] **Step 2: Full gate** — `cd cli && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

- [ ] **Step 3: Real output.** `install`, `init`, and `upgrade` read the latest GitHub release, so they need network access.

  Setup rules for the runs below:
  - Every run uses a throwaway `HOME` and working directory.
  - Runs under `script` set `TERM=xterm-256color`, because console and clap treat an unset `TERM` as no-color.
  - `upgrade` runs last, against a copy of the binary, because it replaces `current_exe()`.

```sh
cd cli && cargo build -q
BIN="$PWD/target/debug/atlas"
TMP=$(mktemp -d); mkdir -p "$TMP/home" "$TMP/bare" "$TMP/pick" "$TMP/repo" "$TMP/ro"
export TERM=xterm-256color

CLICOLOR_FORCE=1 "$BIN" --help | cat -v | head -8
script -qec "env NO_COLOR=1 $BIN --help" /dev/null | cat -v | grep -c '\^\[' || true
CLICOLOR_FORCE=1 HOME="$TMP/home" "$BIN" install --claude | cat -v
(cd "$TMP/repo" && git init -q && CLICOLOR_FORCE=1 HOME="$TMP/bare" "$BIN" init --claude | cat -v)
HOME="$TMP/home" "$BIN" install --claude 2>&1 >/dev/null | cat -v
HOME="$TMP/home" "$BIN" install --claude | cat -v | grep -c '\^\[' || true
printf ' \r' | script -qec "env HOME=$TMP/pick $BIN install" /dev/null | cat -v | head -20
chmod 500 "$TMP/ro"
script -qec "env HOME=$TMP/ro $BIN install --claude" /dev/null | cat -v | tail -3
script -qec "$BIN does-not-exist" /dev/null | cat -v
cp "$BIN" "$TMP/atlas-copy"
script -qec "env HOME=$TMP/home $TMP/atlas-copy upgrade" /dev/null | cat -v
chmod 700 "$TMP/ro"; rm -rf "$TMP"
```

  What each run must show, checked against the spec's behavior table:

  - **`--help` (forced color):** `Commands:` and `Options:` are each preceded by `^[[38;5;79m`. `Usage:` is not.
  - **`NO_COLOR` help under `script`:** prints `0`, so no escapes even on a TTY.
  - **`install` report:**
    - `installed` in `^[[32m`.
    - The tag in `^[[1m` plus `^[[38;5;79m`.
    - `[claude]` in `38;5;173`.
    - Destinations in `^[[2m`.
  - **`init` report** (`$TMP/bare` has no `~/.atlas.config.json`, so the global-agents warning is always printed):
    - The same header and agent styling.
    - Notes in `^[[2m`.
    - `global agents at none; run atlas install` in `^[[33m`.
  - **Piped runs:** the stderr capture is empty, and the stdout escape count prints `0`.
  - **Picker** (fresh `$TMP/pick` home, so nothing is preselected; space toggles claude on, enter confirms):
    - The prompt is in `38;5;79` and the hint in `^[[2m`.
    - The cursor `>` is `38;5;79`.
    - Unchecked inactive rows are `^[[2m`.
    - The confirmed summary shows `claude` in `38;5;79`.
  - **Read-only home:** the last line is `atlas: …`, with `atlas:` carrying `^[[31m` and `^[[1m`, and the message after it plain.
  - **`does-not-exist`:** clap's own error. Its `Usage:` line has no `38;5;79` (it stays out of scope).
  - **`upgrade` copy:** either `already up to date (…)` entirely in `^[[32m`, or `old` in `^[[2m`, ` → `, then `new` in `^[[1m` plus `^[[38;5;79m`, then `(from ekkolyth/atlas)` in `^[[2m`.

  Record any line that doesn't match as a finding for `/implement`'s review. Don't fix it silently.

- [ ] **Step 4: Hand off to the user** to run `atlas install` once in their own terminal and confirm teal reads well on their theme (spec Verification step 3).

- [ ] **Step 5: Commit** — via `/commit`.
