use crate::swap::Agent;
use clap::builder::styling::{Ansi256Color, Color, Style, Styles};
use std::fmt;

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

pub(crate) fn strong() -> console::Style {
    console::Style::new().bold()
}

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

pub(crate) fn agent(agent: Agent) -> console::Style {
    // brand colors as each tool renders them in its own terminal output
    let color = match agent {
        Agent::Claude => 173,
        Agent::Cursor => 245,
        Agent::Opencode => 117,
        Agent::Codex => 33,
        Agent::Copilot => 25,
        Agent::Zed => 250,
    };
    console::Style::new().color256(color).bold()
}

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
        let expected = [
            (Agent::Claude, 173),
            (Agent::Cursor, 245),
            (Agent::Opencode, 117),
            (Agent::Codex, 33),
            (Agent::Copilot, 25),
            (Agent::Zed, 250),
        ];
        for (which, color) in expected {
            let rendered = render(agent(which));
            assert!(
                rendered.contains(&format!("\x1b[38;5;{color}m")),
                "{rendered:?}"
            );
            assert!(rendered.contains("\x1b[1m"), "{rendered:?}");
        }
    }

    use super::error;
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
        assert!(help.contains("\x1b[1m\x1b[38;5;79mCommands:"), "{help:?}");
        assert!(help.contains("\x1b[1m\x1b[38;5;79mOptions:"), "{help:?}");
        assert!(!help.contains("\x1b[38;5;79mUsage:"), "{help:?}");
    }
}
