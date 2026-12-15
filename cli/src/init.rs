use crate::config::{self, AtlasConfig};
use crate::gh::Gh;
use crate::home;
use crate::release::{self, with_completed, HarnessFlags};
use crate::swap::{self, Agent, LocalLayer, SwapReport};
use crate::theme;
use std::path::Path;

// mirrors the list in atlas-migrate/SKILL.md; a test checks the two agree
const REPO_LOCAL_DIRS: [&str; 10] = [
    ".claude/skills",
    ".claude/agents",
    ".cursor/skills",
    ".opencode/skills",
    ".opencode/agents",
    ".opencode/commands",
    ".codex/skills",
    ".codex/agents",
    ".agents/skills",
    ".agents/agents",
];

#[derive(clap::Args)]
pub struct AtlasArgs {
    #[command(flatten)]
    pub harnesses: HarnessFlags,
}

pub fn run(args: &AtlasArgs, gh: &Gh) -> Result<(), String> {
    let root = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    // an unset HOME or unreadable config reads as "no config", never a failure
    let global_config = home::home_dir()
        .ok()
        .and_then(|home| config::load(&home).ok().flatten());
    run_with_root(args, gh, &root, global_config.as_ref())
}

fn run_with_root(
    args: &AtlasArgs,
    gh: &Gh,
    root: &Path,
    global_config: Option<&AtlasConfig>,
) -> Result<(), String> {
    let agents = match args.harnesses.selected() {
        agents if agents.is_empty() => release::prompt_agents(&[])?,
        agents => agents,
    };
    if agents.is_empty() {
        println!("{}", theme::muted().apply_to("nothing selected"));
        return Ok(());
    }

    // acquire + verify everything before any swap
    let downloads = root.join(format!(".ekko-cfg-atlas-{}", std::process::id()));
    std::fs::create_dir(&downloads)
        .map_err(|error| format!("failed to create download directory: {error}"))?;
    let result = acquire_and_install(gh, &agents, &downloads, root, global_config);
    let _ = std::fs::remove_dir_all(&downloads);
    result.map(|(tag, reports)| report(&tag, &agents, &reports))
}

fn acquire_and_install(
    gh: &Gh,
    agents: &[Agent],
    downloads: &Path,
    root: &Path,
    global_config: Option<&AtlasConfig>,
) -> Result<(String, Vec<SwapReport>), String> {
    let tag = release::download(gh, agents, downloads)?;

    let mut reports = Vec::new();
    let mut completed: Vec<&str> = Vec::new();
    for agent in agents {
        let stage = release::extract_one(*agent, downloads, downloads)
            .map_err(|error| with_completed(&completed, error))?;
        match swap::install_agent(*agent, &stage, root) {
            Ok(mut report) => {
                report
                    .warnings
                    .extend(repo_warnings(root, &tag, global_config));
                reports.push(report);
                completed.push(agent.name());
            }
            Err(error) => return Err(with_completed(&completed, error)),
        }
    }
    Ok((tag, reports))
}

pub fn repo_warnings(
    root: &Path,
    installed_tag: &str,
    config: Option<&AtlasConfig>,
) -> Vec<String> {
    let mut warnings = Vec::new();
    let has_repo_local = REPO_LOCAL_DIRS.iter().any(|dir| {
        std::fs::read_dir(root.join(dir)).is_ok_and(|mut entries| entries.next().is_some())
    });
    if has_repo_local {
        warnings.push("repo-local skills, agents, or commands found; run /atlas-migrate".into());
    }
    if config.map(|config| config.release.as_str()) != Some(installed_tag) {
        warnings.push(format!(
            "global agents at {}; run atlas install",
            config.map_or("none", |config| config.release.as_str())
        ));
    }
    warnings
}

fn report_lines(tag: &str, agents: &[Agent], reports: &[SwapReport]) -> Vec<String> {
    let labels: Vec<String> = agents
        .iter()
        .map(|agent| format!("[{}]", agent.name()))
        .collect();
    let width = labels.iter().map(String::len).max().unwrap_or(0);
    let mut lines = vec![format!(
        "{} {}",
        theme::success().apply_to("installed"),
        theme::accent().bold().apply_to(tag)
    )];
    // the shared home is scaffolded once per run but reported per harness;
    // a warning about it belongs under the first harness only
    let mut seen_warnings: Vec<&String> = Vec::new();
    for ((agent, label), swap) in agents.iter().zip(&labels).zip(reports) {
        // pad the plain label so escape codes never skew the column
        let padding = " ".repeat(width - label.len());
        lines.push(format!(
            "  {}{padding}   {}",
            theme::agent(*agent).apply_to(label),
            theme::muted().apply_to(swap.destinations.join("  "))
        ));
        let indent = " ".repeat(2 + width + 3);
        let local_note = match swap.local_layer {
            LocalLayer::Scaffolded => ".agents/rules/local scaffolded".to_string(),
            LocalLayer::Preserved => ".agents/rules/local preserved".to_string(),
            LocalLayer::Mirrored => format!(
                "{}/local mirrored from .agents/rules/local",
                agent.rules_dir()
            ),
        };
        lines.push(format!("{indent}{}", theme::muted().apply_to(local_note)));
        if agents.first() == Some(agent) {
            let note = if swap.scaffolded_creds {
                "creds.json scaffolded"
            } else {
                "creds.json left as-is"
            };
            lines.push(format!("{indent}{}", theme::muted().apply_to(note)));
        }
        for warning in &swap.warnings {
            if seen_warnings.contains(&warning) {
                continue;
            }
            seen_warnings.push(warning);
            lines.push(format!("{indent}{}", theme::warning().apply_to(warning)));
        }
    }
    lines
}

fn report(tag: &str, agents: &[Agent], reports: &[SwapReport]) {
    for line in report_lines(tag, agents, reports) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::{repo_warnings, report_lines, run_with_root, AtlasArgs};
    use crate::config::AtlasConfig;
    use crate::release::HarnessFlags;
    use crate::swap::{Agent, LocalLayer, SwapReport};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-atlas-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    #[cfg(unix)]
    fn write_shim(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("gh");
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn sha256_hex(data: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn swap(destinations: &[&str], local_layer: LocalLayer, warnings: &[&str]) -> SwapReport {
        SwapReport {
            destinations: destinations.iter().map(|d| d.to_string()).collect(),
            local_layer,
            scaffolded_creds: false,
            warnings: warnings.iter().map(|w| w.to_string()).collect(),
        }
    }

    #[test]
    fn report_lines_align_and_indent() {
        console::set_colors_enabled(false);
        let agents = [Agent::Claude, Agent::Codex, Agent::Zed];
        let reports = [
            swap(
                &[".claude/rules", ".claude/skills", ".claude/agents"],
                LocalLayer::Preserved,
                &[],
            ),
            swap(
                &[
                    "AGENTS.md",
                    ".codex/rules",
                    ".agents/skills",
                    ".codex/agents",
                ],
                LocalLayer::Scaffolded,
                &[],
            ),
            swap(
                &["AGENTS.md", ".agents/rules", ".agents/skills"],
                LocalLayer::Scaffolded,
                &["AGENTS.md shadowed by .cursorrules — Zed reads that first"],
            ),
        ];
        let lines = report_lines("dvcfg-20260906-183548", &agents, &reports);
        assert_eq!(
            lines,
            vec![
                "installed dvcfg-20260906-183548",
                "  [claude]   .claude/rules  .claude/skills  .claude/agents",
                "             .agents/rules/local preserved",
                "             creds.json left as-is",
                "  [codex]    AGENTS.md  .codex/rules  .agents/skills  .codex/agents",
                "             .agents/rules/local scaffolded",
                "  [zed]      AGENTS.md  .agents/rules  .agents/skills",
                "             .agents/rules/local scaffolded",
                "             AGENTS.md shadowed by .cursorrules — Zed reads that first",
            ]
        );
    }

    #[test]
    fn report_lines_pad_to_selected_agents_only() {
        console::set_colors_enabled(false);
        let reports = [swap(&[".agents/rules"], LocalLayer::Scaffolded, &[])];
        let lines = report_lines("dvcfg-1", &[Agent::Zed], &reports);
        assert_eq!(lines[1], "  [zed]   .agents/rules");
    }

    #[cfg(unix)]
    fn claude_rules_gh(fixture: &Path) -> crate::gh::Gh {
        // fixture bundle → claude.tar.gz with the top-level kinds layout
        let bundle = fixture.join("bundle");
        std::fs::create_dir_all(bundle.join("rules")).unwrap();
        std::fs::write(bundle.join("rules/general.md"), "new rule").unwrap();
        let fixtures = fixture.join("assets");
        std::fs::create_dir(&fixtures).unwrap();
        let status = std::process::Command::new("tar")
            .args(["-czf"])
            .arg(fixtures.join("claude.tar.gz"))
            .args(["-C"])
            .arg(&bundle)
            .args(["rules"])
            .status()
            .unwrap();
        assert!(status.success());
        let tarball_bytes = std::fs::read(fixtures.join("claude.tar.gz")).unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            format!("{}  claude.tar.gz\n", sha256_hex(&tarball_bytes)),
        )
        .unwrap();

        let shim = write_shim(
            fixture,
            r#"if [ "$1" = "api" ]; then echo "v2099.0.0"; exit 0; fi
if [ "$1" = "release" ]; then
    dir=""; pattern=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --dir) dir="$2"; shift 2 ;;
            --pattern) pattern="$2"; shift 2 ;;
            *) shift ;;
        esac
    done
    cp "$ATLAS_TEST_FIXTURES/$pattern" "$dir/"
    exit 0
fi
exit 0"#,
        );
        let gh = crate::gh::Gh::with_program_and_env(
            shim,
            vec![("ATLAS_TEST_FIXTURES".into(), fixtures.display().to_string())],
        );

        gh
    }

    #[cfg(unix)]
    #[test]
    fn atlas_installs_a_selected_agent_end_to_end() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".claude/rules/local")).unwrap();
        std::fs::write(root.join(".claude/rules/local/mine.md"), "precious").unwrap();

        let gh = claude_rules_gh(&fixture);

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
        };
        run_with_root(&args, &gh, &root, None).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/local/mine.md")).unwrap(),
            "precious"
        );
        // no stage dirs left behind
        let leftovers: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                name.starts_with(".ekko-cfg-atlas-").then_some(name)
            })
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atlas_appends_repo_warnings_to_every_swap_report() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let downloads = fixture.join("downloads");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir(&downloads).unwrap();
        let gh = claude_rules_gh(&fixture);

        let (tag, reports) =
            super::acquire_and_install(&gh, &[Agent::Claude], &downloads, &root, None).unwrap();

        assert_eq!(tag, "v2099.0.0");
        assert!(
            reports[0]
                .warnings
                .contains(&"global agents at none; run atlas install".to_string()),
            "{:?}",
            reports[0].warnings
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atlas_aborts_before_any_swap_on_checksum_mismatch() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".claude/rules")).unwrap();
        std::fs::write(root.join(".claude/rules/old.md"), "old rule").unwrap();

        let fixtures = fixture.join("assets");
        std::fs::create_dir(&fixtures).unwrap();
        std::fs::write(fixtures.join("claude.tar.gz"), "tampered bytes").unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            "0000000000000000000000000000000000000000000000000000000000000000  claude.tar.gz\n",
        )
        .unwrap();

        let shim = write_shim(
            &fixture,
            r#"if [ "$1" = "api" ]; then echo "v2099.0.0"; exit 0; fi
if [ "$1" = "release" ]; then
    dir=""; pattern=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --dir) dir="$2"; shift 2 ;;
            --pattern) pattern="$2"; shift 2 ;;
            *) shift ;;
        esac
    done
    cp "$ATLAS_TEST_FIXTURES/$pattern" "$dir/"
    exit 0
fi
exit 0"#,
        );
        let gh = crate::gh::Gh::with_program_and_env(
            shim,
            vec![("ATLAS_TEST_FIXTURES".into(), fixtures.display().to_string())],
        );

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
        };
        let error = run_with_root(&args, &gh, &root, None).unwrap_err();
        assert!(error.contains("checksum mismatch"), "{error}");
        // repo untouched
        assert!(root.join(".claude/rules/old.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atlas_reports_completed_agents_before_a_mid_run_failure() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();

        // claude's tarball is valid and installs cleanly
        let bundle = fixture.join("bundle");
        std::fs::create_dir_all(bundle.join("rules")).unwrap();
        std::fs::write(bundle.join("rules/general.md"), "new rule").unwrap();
        let fixtures = fixture.join("assets");
        std::fs::create_dir(&fixtures).unwrap();
        let status = std::process::Command::new("tar")
            .args(["-czf"])
            .arg(fixtures.join("claude.tar.gz"))
            .args(["-C"])
            .arg(&bundle)
            .args(["rules"])
            .status()
            .unwrap();
        assert!(status.success());

        // cursor's tarball is corrupt but checksum-valid, so it fails during
        // the swap loop rather than at the up-front checksum check
        std::fs::write(fixtures.join("cursor.tar.gz"), "not a real tarball").unwrap();

        let claude_bytes = std::fs::read(fixtures.join("claude.tar.gz")).unwrap();
        let cursor_bytes = std::fs::read(fixtures.join("cursor.tar.gz")).unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            format!(
                "{}  claude.tar.gz\n{}  cursor.tar.gz\n",
                sha256_hex(&claude_bytes),
                sha256_hex(&cursor_bytes),
            ),
        )
        .unwrap();

        let shim = write_shim(
            &fixture,
            r#"if [ "$1" = "api" ]; then echo "v2099.0.0"; exit 0; fi
if [ "$1" = "release" ]; then
    dir=""; pattern=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --dir) dir="$2"; shift 2 ;;
            --pattern) pattern="$2"; shift 2 ;;
            *) shift ;;
        esac
    done
    cp "$ATLAS_TEST_FIXTURES/$pattern" "$dir/"
    exit 0
fi
exit 0"#,
        );
        let gh = crate::gh::Gh::with_program_and_env(
            shim,
            vec![("ATLAS_TEST_FIXTURES".into(), fixtures.display().to_string())],
        );

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                cursor: true,
                ..Default::default()
            },
        };
        let error = run_with_root(&args, &gh, &root, None).unwrap_err();

        assert!(error.contains("claude installed"), "{error}");
        assert!(
            error.contains("tar extraction failed for cursor.tar.gz"),
            "{error}"
        );
        // claude's swap already landed and is a valid install, not a partial one
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    fn config_at(release: &str) -> AtlasConfig {
        AtlasConfig {
            release: release.into(),
            harnesses: Vec::new(),
            installed: Default::default(),
        }
    }

    #[test]
    fn repo_warnings_flag_a_non_empty_repo_local_directory() {
        let root = fixture_dir();
        std::fs::create_dir_all(root.join(".claude/skills/x")).unwrap();
        let config = config_at("atlas-1");

        let warnings = repo_warnings(&root, "atlas-1", Some(&config));

        assert_eq!(
            warnings,
            ["repo-local skills, agents, or commands found; run /atlas-migrate"]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn repo_warnings_ignore_an_empty_repo_local_directory() {
        let root = fixture_dir();
        std::fs::create_dir_all(root.join(".claude/skills")).unwrap();
        let config = config_at("atlas-1");

        assert!(repo_warnings(&root, "atlas-1", Some(&config)).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn repo_warnings_cover_every_repo_local_directory() {
        for dir in super::REPO_LOCAL_DIRS {
            let root = fixture_dir();
            std::fs::create_dir_all(root.join(dir).join("x")).unwrap();
            let config = config_at("atlas-1");

            let warnings = repo_warnings(&root, "atlas-1", Some(&config));

            assert_eq!(warnings.len(), 1, "{dir}: {warnings:?}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn atlas_migrate_skill_lists_every_repo_local_directory() {
        let skill = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/skills/atlas-migrate/SKILL.md"),
        )
        .unwrap();
        for dir in super::REPO_LOCAL_DIRS {
            assert!(
                skill.contains(&format!("`{dir}`")),
                "atlas-migrate/SKILL.md does not list {dir}"
            );
        }
    }

    #[test]
    fn repo_warnings_report_missing_global_config_as_none() {
        let root = fixture_dir();

        let warnings = repo_warnings(&root, "atlas-1", None);

        assert_eq!(warnings, ["global agents at none; run atlas install"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn repo_warnings_report_a_stale_global_release() {
        let root = fixture_dir();
        let config = config_at("atlas-1");

        let warnings = repo_warnings(&root, "atlas-2", Some(&config));

        assert_eq!(warnings, ["global agents at atlas-1; run atlas install"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn repo_warnings_are_empty_for_a_clean_repo_on_the_current_release() {
        let root = fixture_dir();
        let config = config_at("atlas-2");

        assert!(repo_warnings(&root, "atlas-2", Some(&config)).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}
