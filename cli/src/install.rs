use crate::config::{self, AtlasConfig};
use crate::ecosystem::{self, Ecosystem};
use crate::global::{self, GlobalFailure, GlobalReport};
use crate::home;
use crate::release::{self, EcosystemFlags, HarnessFlags};
use crate::releases::Releases;
use crate::swap::Agent;
use crate::theme;
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static RUN_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[derive(clap::Args)]
pub struct AgentsArgs {
    #[command(flatten)]
    pub harnesses: HarnessFlags,
    #[command(flatten)]
    pub ecosystems: EcosystemFlags,
}

pub fn run(args: &AgentsArgs, releases: &Releases) -> Result<(), String> {
    run_with_home(
        args,
        releases,
        &home::home_dir()?,
        std::io::stdin().is_terminal(),
    )
}

fn run_with_home(
    args: &AgentsArgs,
    releases: &Releases,
    home: &Path,
    interactive: bool,
) -> Result<(), String> {
    let previous = config::load(home)?;
    let agents = match args.harnesses.selected() {
        agents if agents.is_empty() => {
            release::prompt_agents(&release::preselection(previous.as_ref()))?
        }
        agents => agents,
    };
    if agents.is_empty() {
        println!("{}", theme::muted().apply_to("nothing selected"));
        return Ok(());
    }
    let ecosystems = ecosystem::resolve(
        &args.ecosystems,
        previous.as_ref().map(|config| &config.ecosystems),
        ecosystem::Prompt::Always,
        interactive,
        ecosystem::prompt_ecosystems,
    )?;
    install_agents(releases, &agents, &ecosystems, home, previous)
}

pub(crate) fn install_agents(
    releases: &Releases,
    agents: &[Agent],
    ecosystems: &[Ecosystem],
    home: &Path,
    previous: Option<AtlasConfig>,
) -> Result<(), String> {
    let downloads = std::env::temp_dir().join(format!(
        "atlas-install-{}-{}",
        std::process::id(),
        RUN_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = acquire_and_install(releases, agents, ecosystems, &downloads, home, previous);
    let _ = std::fs::remove_dir_all(&downloads);
    let (tag, report, save_error) = result?;
    for line in report_lines(&tag, agents, &report) {
        println!("{line}");
    }
    save_error.map_or(Ok(()), Err)
}

fn acquire_and_install(
    releases: &Releases,
    agents: &[Agent],
    ecosystems: &[Ecosystem],
    downloads: &Path,
    home: &Path,
    previous: Option<AtlasConfig>,
) -> Result<(String, GlobalReport, Option<String>), String> {
    std::fs::create_dir(downloads)
        .map_err(|error| format!("failed to create download directory: {error}"))?;
    let tag = releases.latest_tag()?;
    release::download(releases, &tag, agents, downloads)?;
    let mut stages: Vec<(Agent, PathBuf)> = Vec::new();
    for agent in agents {
        let stage = release::extract_one(*agent, downloads, downloads)?;
        ecosystem::filter_stage(&stage, ecosystems)
            .map_err(|error| format!("{}: {error}", agent.tarball()))?;
        stages.push((*agent, stage));
    }

    let previous_installed = previous
        .as_ref()
        .map(|config| config.installed.clone())
        .unwrap_or_default();
    match global::install_global(&stages, home, &previous_installed) {
        Ok(report) => {
            let save_error = config::save(
                home,
                &AtlasConfig {
                    release: tag.clone(),
                    harnesses: agents
                        .iter()
                        .map(|agent| agent.name().to_string())
                        .collect(),
                    ecosystems: Some(ecosystem::names(ecosystems)),
                    installed: merged(&previous_installed, &report),
                },
            )
            .err();
            Ok((tag, report, save_error))
        }
        Err(GlobalFailure {
            partial,
            failed,
            error,
        }) => {
            // the release stays at the previous tag: the install is incomplete,
            // but what did land must still be recorded so it can be retired
            let save_error = previous.and_then(|previous| {
                config::save(
                    home,
                    &AtlasConfig {
                        installed: merged(&previous.installed, &partial),
                        ..previous
                    },
                )
                .err()
            });
            let finished: Vec<&str> = partial
                .installed
                .keys()
                .map(String::as_str)
                .filter(|label| *label != failed)
                .collect();
            let mut message = release::with_completed(&finished, error);
            if let Some(save_error) = save_error {
                message.push_str(&format!(
                    "; also failed to save ~/{}: {save_error}",
                    config::FILE_NAME
                ));
            }
            Err(message)
        }
    }
}

fn merged(
    previous: &BTreeMap<String, Vec<String>>,
    report: &GlobalReport,
) -> BTreeMap<String, Vec<String>> {
    let mut installed = previous.clone();
    installed.extend(report.installed.clone());
    installed
}

fn report_lines(tag: &str, agents: &[Agent], report: &GlobalReport) -> Vec<String> {
    let labels: Vec<String> = agents
        .iter()
        .map(|agent| format!("[{}]", agent.name()))
        .collect();
    let width = labels.iter().map(String::len).max().unwrap_or(0);
    let mut lines = vec![
        format!(
            "{} {}",
            theme::success().apply_to("installed"),
            theme::accent().bold().apply_to(tag)
        ),
        String::new(),
    ];
    for (agent, label) in agents.iter().zip(&labels) {
        let styled = theme::agent(*agent).apply_to(label);
        let destinations = global::labels(*agent);
        if destinations.is_empty() {
            lines.push(format!("  {styled}"));
            continue;
        }
        let padding = " ".repeat(width - label.len());
        lines.push(format!(
            "  {styled}{padding}   {}",
            theme::muted().apply_to(destinations.join("  "))
        ));
    }
    let indent = " ".repeat(2 + width + 3);
    if !report.removed.is_empty() || !report.warnings.is_empty() {
        lines.push(String::new());
    }
    for path in &report.removed {
        lines.push(format!(
            "{indent}{}",
            theme::muted().apply_to(format!("removed {path} (retired)"))
        ));
    }
    for warning in &report.warnings {
        lines.push(format!("{indent}{}", theme::warning().apply_to(warning)));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{acquire_and_install, report_lines, run_with_home, AgentsArgs};
    use crate::config::{self, AtlasConfig};
    use crate::ecosystem::{names, ALL};
    use crate::global::GlobalReport;
    use crate::release::{EcosystemFlags, HarnessFlags};
    use crate::swap::Agent;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-agents-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    fn sha256_hex(data: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn claude_args() -> AgentsArgs {
        AgentsArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        }
    }

    /// Writes a claude tarball holding `files` (relative path, content) and
    /// a matching checksums.txt into `assets`.
    fn write_assets(fixture: &Path, assets: &Path, files: &[(&str, &str)]) {
        let bundle = fixture.join("bundle");
        let _ = std::fs::remove_dir_all(&bundle);
        for (path, content) in files {
            let file = bundle.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, content).unwrap();
        }
        if !files.iter().any(|(path, _)| *path == "ecosystems.json") {
            std::fs::write(
                bundle.join("ecosystems.json"),
                include_str!("../tests/testdata/empty-ecosystems.json"),
            )
            .unwrap();
        }
        std::fs::create_dir_all(assets).unwrap();
        let mut command = std::process::Command::new("tar");
        command
            .arg("-czf")
            .arg(assets.join("claude.tar.gz"))
            .arg("-C")
            .arg(&bundle);
        for kind in std::fs::read_dir(&bundle).unwrap() {
            command.arg(kind.unwrap().file_name());
        }
        assert!(command.status().unwrap().success());
        let bytes = std::fs::read(assets.join("claude.tar.gz")).unwrap();
        std::fs::write(
            assets.join("checksums.txt"),
            format!("{}  claude.tar.gz\n", sha256_hex(&bytes)),
        )
        .unwrap();
    }

    fn serve_releases(assets: &Path) -> crate::releases::Releases {
        crate::releases::Releases::at(&crate::test_server::serve(
            assets.to_path_buf(),
            Some("v2099.0.0"),
        ))
    }

    fn installed(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        entries
            .iter()
            .map(|(key, names)| {
                (
                    key.to_string(),
                    names.iter().map(|name| name.to_string()).collect(),
                )
            })
            .collect()
    }

    fn save_previous(home: &Path, release: &str, entries: &[(&str, &[&str])]) {
        config::save(
            home,
            &AtlasConfig {
                release: release.into(),
                harnesses: vec!["codex".into()],
                ecosystems: None,
                installed: installed(entries),
            },
        )
        .unwrap();
    }

    #[test]
    fn report_lines_align_and_list_removals_once() {
        console::set_colors_enabled(false);
        let report = GlobalReport {
            installed: BTreeMap::new(),
            removed: vec!["~/.claude/skills/old-skill".into()],
            warnings: vec![
                "~/.claude/skills/theirs is now a symlink; left in place and no longer tracked"
                    .into(),
            ],
        };

        let lines = report_lines(
            "atlas-20261026-120000",
            &[Agent::Claude, Agent::Codex],
            &report,
        );

        assert_eq!(
            lines,
            vec![
                "installed atlas-20261026-120000",
                "",
                "  [claude]   ~/.claude/skills  ~/.claude/agents",
                "  [codex]    ~/.agents/skills  ~/.codex/agents",
                "",
                "             removed ~/.claude/skills/old-skill (retired)",
                "             ~/.claude/skills/theirs is now a symlink; left in place and no longer tracked",
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn installs_and_records_without_the_home_path() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        write_assets(
            &fixture,
            &assets,
            &[("skills/foo/SKILL.md", "foo"), ("agents/bar.md", "bar")],
        );

        run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap();

        assert!(home.join(".claude/skills/foo/SKILL.md").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.release, "v2099.0.0");
        assert_eq!(saved.harnesses, ["claude"]);
        assert_eq!(
            saved.installed,
            installed(&[
                ("~/.claude/agents", &["bar.md"]),
                ("~/.claude/skills", &["foo"])
            ])
        );
        let raw = std::fs::read_to_string(home.join(".atlas.config.json")).unwrap();
        assert!(!raw.contains(&home.display().to_string()), "{raw}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_second_run_retires_entries_the_release_no_longer_ships() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        let releases = serve_releases(&assets);
        write_assets(
            &fixture,
            &assets,
            &[("skills/foo/SKILL.md", "foo"), ("agents/bar.md", "bar")],
        );
        run_with_home(&claude_args(), &releases, &home, false).unwrap();
        write_assets(&fixture, &assets, &[("skills/foo/SKILL.md", "foo")]);

        run_with_home(&claude_args(), &releases, &home, false).unwrap();

        assert!(!home.join(".claude/agents/bar.md").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.installed["~/.claude/agents"], Vec::<String>::new());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_retired_entry_replaced_by_a_symlink_is_left_in_place_and_forgotten() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let other_install = home.join(".agents/skills/miso");
        std::fs::create_dir_all(&other_install).unwrap();
        std::fs::write(other_install.join("SKILL.md"), "theirs").unwrap();
        std::fs::create_dir_all(home.join(".claude/skills")).unwrap();
        std::os::unix::fs::symlink(&other_install, home.join(".claude/skills/miso")).unwrap();
        save_previous(&home, "atlas-1", &[("~/.claude/skills", &["foo", "miso"])]);
        let assets = fixture.join("assets");
        write_assets(&fixture, &assets, &[("skills/foo/SKILL.md", "foo")]);

        let (_, report, _) = acquire_and_install(
            &serve_releases(&assets),
            &[Agent::Claude],
            &[],
            &fixture.join("downloads"),
            &home,
            config::load::<AtlasConfig>(&home).unwrap(),
        )
        .unwrap();

        assert_eq!(
            std::fs::read_to_string(home.join(".claude/skills/miso/SKILL.md")).unwrap(),
            "theirs"
        );
        assert_eq!(
            report.warnings,
            ["~/.claude/skills/miso is now a symlink; left in place and no longer tracked"]
        );
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.release, "v2099.0.0");
        assert_eq!(saved.installed["~/.claude/skills"], ["foo"]);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn harnesses_not_selected_keep_their_recorded_lists() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        save_previous(&home, "atlas-1", &[("~/.codex/agents", &["x.toml"])]);
        let assets = fixture.join("assets");
        write_assets(&fixture, &assets, &[("skills/foo/SKILL.md", "foo")]);

        run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap();

        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.release, "v2099.0.0");
        assert_eq!(saved.installed["~/.codex/agents"], ["x.toml"]);
        assert_eq!(saved.installed["~/.claude/skills"], ["foo"]);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    const RUST_MANIFEST: &str = r#"{"ecosystems":{"typescript":[],"react":[],"go":[],"rust":["skills/rust"],"db":[],"lua":[]}}"#;

    fn write_rust_assets(fixture: &Path, assets: &Path) {
        write_assets(
            fixture,
            assets,
            &[
                ("skills/foo/SKILL.md", "foo"),
                ("skills/rust/SKILL.md", "rust"),
                ("ecosystems.json", RUST_MANIFEST),
            ],
        );
    }

    #[cfg(unix)]
    #[test]
    fn ecosystem_flags_replace_the_recorded_ecosystems() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        config::save(
            &home,
            &AtlasConfig {
                release: "atlas-1".into(),
                harnesses: vec!["claude".into()],
                ecosystems: Some(vec!["go".into()]),
                installed: BTreeMap::new(),
            },
        )
        .unwrap();
        let assets = fixture.join("assets");
        write_rust_assets(&fixture, &assets);
        let args = AgentsArgs {
            ecosystems: EcosystemFlags {
                rust: true,
                ..Default::default()
            },
            ..claude_args()
        };

        run_with_home(&args, &serve_releases(&assets), &home, false).unwrap();

        assert!(home.join(".claude/skills/rust/SKILL.md").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.ecosystems, Some(vec!["rust".to_string()]));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_old_config_installs_every_ecosystem_and_records_it() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        std::fs::write(
            home.join(config::FILE_NAME),
            r#"{"release":"v1","harnesses":["claude"],"installed":{}}"#,
        )
        .unwrap();
        let assets = fixture.join("assets");
        write_rust_assets(&fixture, &assets);

        run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap();

        assert!(home.join(".claude/skills/rust/SKILL.md").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.ecosystems, Some(names(&ALL)));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn no_record_without_a_terminal_installs_core_only() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        write_rust_assets(&fixture, &assets);

        run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap();

        assert!(home.join(".claude/skills/foo/SKILL.md").exists());
        assert!(!home.join(".claude/skills/rust").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.ecosystems, Some(Vec::new()));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_bad_manifest_writes_nothing() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        write_assets(
            &fixture,
            &assets,
            &[
                ("skills/foo/SKILL.md", "foo"),
                (
                    "ecosystems.json",
                    r#"{"ecosystems":{"typescript":[],"react":[],"go":[],"rust":[],"db":[],"lua":[],"python":[]}}"#,
                ),
            ],
        );

        let error =
            run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap_err();

        assert!(error.contains("claude.tar.gz"), "{error}");
        assert!(error.contains("ecosystems.json"), "{error}");
        assert!(!home.join(".claude").exists());
        assert!(!home.join(config::FILE_NAME).exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_checksum_mismatch_writes_nothing() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        write_assets(&fixture, &assets, &[("skills/foo/SKILL.md", "foo")]);
        std::fs::write(assets.join("claude.tar.gz"), "tampered bytes").unwrap();

        let error =
            run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap_err();

        assert!(error.contains("checksum mismatch"), "{error}");
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_mid_run_failure_keeps_the_release_and_records_what_landed() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir_all(home.join(".claude")).unwrap();
        std::fs::write(home.join(".claude/agents"), "in the way").unwrap();
        save_previous(
            &home,
            "atlas-1",
            &[
                ("~/.claude/agents", &["old.md"]),
                ("~/.claude/skills", &["old"]),
            ],
        );
        let assets = fixture.join("assets");
        write_assets(
            &fixture,
            &assets,
            &[("skills/foo/SKILL.md", "foo"), ("agents/bar.md", "bar")],
        );

        let error =
            run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap_err();

        assert!(
            error.starts_with("~/.claude/skills installed; then"),
            "{error}"
        );
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.release, "atlas-1");
        assert_eq!(saved.harnesses, ["codex"]);
        assert_eq!(saved.installed["~/.claude/skills"], ["foo"]);
        assert_eq!(saved.installed["~/.claude/agents"], ["old.md"]);
        assert_eq!(saved.ecosystems, None);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_mid_run_failure_without_a_previous_config_writes_no_config() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir_all(home.join(".claude")).unwrap();
        std::fs::write(home.join(".claude/agents"), "in the way").unwrap();
        let assets = fixture.join("assets");
        write_assets(
            &fixture,
            &assets,
            &[("skills/foo/SKILL.md", "foo"), ("agents/bar.md", "bar")],
        );

        run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap_err();

        assert!(home.join(".claude/skills/foo/SKILL.md").exists());
        assert!(!home.join(".atlas.config.json").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_existing_download_directory_fails_before_downloading() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        let assets = fixture.join("assets");
        write_assets(&fixture, &assets, &[("skills/foo/SKILL.md", "foo")]);
        let downloads = fixture.join("downloads");
        std::fs::create_dir(&downloads).unwrap();

        let error = acquire_and_install(
            &serve_releases(&assets),
            &[Agent::Claude],
            &[],
            &downloads,
            &home,
            None,
        )
        .unwrap_err();

        assert!(
            error.contains("failed to create download directory"),
            "{error}"
        );
        assert_eq!(std::fs::read_dir(&downloads).unwrap().count(), 0);
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_config_save_keeps_the_install_error_and_what_landed() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        std::fs::create_dir_all(home.join(".claude/skills")).unwrap();
        std::fs::write(home.join(".claude/agents"), "in the way").unwrap();
        save_previous(&home, "atlas-1", &[]);
        // load follows a symlink but write_atomically refuses one, and unlike a read-only
        // home this still fails when the tests run as root
        let config_path = home.join(".atlas.config.json");
        let target = fixture.join("previous-config.json");
        std::fs::rename(&config_path, &target).unwrap();
        std::os::unix::fs::symlink(&target, &config_path).unwrap();
        let assets = fixture.join("assets");
        write_assets(
            &fixture,
            &assets,
            &[("skills/foo/SKILL.md", "foo"), ("agents/bar.md", "bar")],
        );

        let error =
            run_with_home(&claude_args(), &serve_releases(&assets), &home, false).unwrap_err();

        assert!(
            error.starts_with("~/.claude/skills installed; then"),
            "{error}"
        );
        assert!(
            error.contains("; also failed to save ~/.atlas.config.json: "),
            "{error}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn a_harness_without_global_destinations_has_no_trailing_whitespace() {
        console::set_colors_enabled(false);
        let report = GlobalReport {
            installed: BTreeMap::new(),
            removed: vec![],
            warnings: vec![],
        };

        let lines = report_lines("atlas-1", &[Agent::Claude, Agent::Copilot], &report);

        assert_eq!(lines[3], "  [copilot]");
    }
}
