use crate::config::{self, AtlasConfig, RepoConfig};
use crate::ecosystem::{self, Ecosystem};
use crate::home;
use crate::release::{self, with_completed, EcosystemFlags, HarnessFlags};
use crate::releases::Releases;
use crate::swap::{self, Agent, LocalLayer, SwapReport};
use crate::theme;
use std::io::IsTerminal;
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
    #[command(flatten)]
    pub ecosystems: EcosystemFlags,
}

pub fn run(args: &AtlasArgs, releases: &Releases) -> Result<(), String> {
    let root = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    // an unset HOME or unreadable config reads as "no config", never a failure
    let global_config = home::home_dir()
        .ok()
        .and_then(|home| config::load(&home).ok().flatten());
    run_with_root(
        args,
        releases,
        &root,
        global_config.as_ref(),
        std::io::stdin().is_terminal(),
    )
}

fn run_with_root(
    args: &AtlasArgs,
    releases: &Releases,
    root: &Path,
    global_config: Option<&AtlasConfig>,
    interactive: bool,
) -> Result<(), String> {
    let recorded: Option<RepoConfig> = config::load(&root.join(config::REPO_DIR))?;
    let flagged = args.harnesses.selected();
    let flagged_any = !flagged.is_empty();
    let agents = match (flagged_any, &recorded) {
        (true, _) => flagged,
        (false, Some(record)) => release::agents_named(&record.harnesses),
        (false, None) => release::prompt_agents(&[])?,
    };
    if agents.is_empty() {
        println!("{}", theme::muted().apply_to("nothing selected"));
        return Ok(());
    }
    let ecosystems = ecosystem::resolve(
        &args.ecosystems,
        recorded.as_ref().map(|record| &record.ecosystems),
        ecosystem::Prompt::WithoutRecord,
        interactive,
        ecosystem::prompt_ecosystems,
    )?;
    let selected_names = ecosystem::names(&ecosystems);

    let tag = releases.latest_tag()?;
    // the record is committed but the installed rules are gitignored, so a fresh
    // clone or worktree has a current record and nothing on disk; the committed
    // local layer can sit inside the rules folder, so it doesn't count
    let installed = agents.iter().all(|agent| {
        std::fs::read_dir(root.join(agent.rules_dir()))
            .is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name() != "local"))
    });
    if !flagged_any
        && installed
        && recorded.as_ref().is_some_and(|record| {
            record.release == tag && record.ecosystems.as_deref() == Some(selected_names.as_slice())
        })
    {
        println!("already up to date ({tag})");
        return Ok(());
    }

    // acquire + verify everything before any swap
    let downloads = root.join(format!(".atlas-sync-{}", std::process::id()));
    std::fs::create_dir(&downloads)
        .map_err(|error| format!("failed to create download directory: {error}"))?;
    let result = acquire_and_install(
        releases,
        &tag,
        &agents,
        &ecosystems,
        &downloads,
        root,
        global_config,
    );
    let _ = std::fs::remove_dir_all(&downloads);
    let reports = match result {
        Ok(reports) => reports,
        Err(failure) => {
            // a swapped harness already holds the new selection, so record the
            // attempt; the empty release never matches a tag, so the next sync retries
            let mut message = failure.error;
            if let (true, Some(record)) = (failure.swapped, &recorded) {
                let attempted = RepoConfig {
                    release: String::new(),
                    harnesses: record.harnesses.clone(),
                    ecosystems: Some(selected_names),
                };
                if let Err(save_error) = config::save(&root.join(config::REPO_DIR), &attempted) {
                    message.push_str(&format!(
                        "; also failed to save {}/{}: {save_error}",
                        config::REPO_DIR,
                        config::FILE_NAME
                    ));
                }
            }
            return Err(message);
        }
    };

    let save_error = config::save(
        &root.join(config::REPO_DIR),
        &RepoConfig {
            release: tag.clone(),
            harnesses: agents
                .iter()
                .map(|agent| agent.name().to_string())
                .collect(),
            ecosystems: Some(selected_names),
        },
    )
    .err();
    let previous = recorded.as_ref().map(|record| record.release.as_str());
    report(&tag, previous, &agents, &reports);
    save_error.map_or(Ok(()), Err)
}

#[derive(Debug)]
struct InstallFailure {
    error: String,
    // true once a swap was attempted; a failed swap may already have replaced the rules folder
    swapped: bool,
}

fn acquire_and_install(
    releases: &Releases,
    tag: &str,
    agents: &[Agent],
    ecosystems: &[Ecosystem],
    downloads: &Path,
    root: &Path,
    global_config: Option<&AtlasConfig>,
) -> Result<Vec<SwapReport>, InstallFailure> {
    let before_swap = |error: String| InstallFailure {
        error,
        swapped: false,
    };
    release::download(releases, tag, agents, downloads).map_err(before_swap)?;

    // extract and filter every stage before the first swap, so a bad tarball
    // or manifest leaves the repo untouched
    let mut stages = Vec::new();
    for agent in agents {
        let stage = release::extract_one(*agent, downloads, downloads).map_err(before_swap)?;
        ecosystem::filter_stage(&stage, ecosystems)
            .map_err(|error| before_swap(format!("{}: {error}", agent.tarball())))?;
        stages.push((*agent, stage));
    }

    let mut reports = Vec::new();
    let mut completed: Vec<&str> = Vec::new();
    for (agent, stage) in &stages {
        match swap::install_agent(*agent, stage, root) {
            Ok(mut report) => {
                report
                    .warnings
                    .extend(repo_warnings(root, tag, global_config));
                reports.push(report);
                completed.push(agent.name());
            }
            Err(error) => {
                return Err(InstallFailure {
                    error: with_completed(&completed, error),
                    swapped: true,
                });
            }
        }
    }
    Ok(reports)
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
    match config {
        // upgrade only refreshes agents that install already put in place
        None => warnings.push("global agents at none; run atlas install".into()),
        Some(config) if config.release != installed_tag => warnings.push(format!(
            "global agents at {}; run atlas upgrade",
            config.release
        )),
        Some(_) => {}
    }
    warnings
}

fn report_lines(
    tag: &str,
    previous: Option<&str>,
    agents: &[Agent],
    reports: &[SwapReport],
) -> Vec<String> {
    let labels: Vec<String> = agents
        .iter()
        .map(|agent| format!("[{}]", agent.name()))
        .collect();
    let width = labels.iter().map(String::len).max().unwrap_or(0);
    let new_tag = theme::accent().bold().apply_to(tag);
    let header = match previous {
        Some(old) if old != tag => format!("{} → {new_tag}", theme::muted().apply_to(old)),
        _ => format!("{} {new_tag}", theme::success().apply_to("installed")),
    };
    let mut lines = vec![header];
    // the shared home is scaffolded once per run but reported per harness;
    // a warning about it belongs under the first harness only
    let mut seen_warnings: Vec<&String> = Vec::new();
    for ((agent, label), swap) in agents.iter().zip(&labels).zip(reports) {
        lines.push(String::new());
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

fn report(tag: &str, previous: Option<&str>, agents: &[Agent], reports: &[SwapReport]) {
    for line in report_lines(tag, previous, agents, reports) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::{repo_warnings, report_lines, run_with_root, AtlasArgs};
    use crate::config::{self, AtlasConfig, RepoConfig};
    use crate::ecosystem::{names, ALL};
    use crate::release::{EcosystemFlags, HarnessFlags};
    use crate::swap::{Agent, LocalLayer, SwapReport};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const EMPTY_MANIFEST: &str = include_str!("../tests/testdata/empty-ecosystems.json");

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
        let lines = report_lines("dvcfg-20260906-183548", None, &agents, &reports);
        assert_eq!(
            lines,
            vec![
                "installed dvcfg-20260906-183548",
                "",
                "  [claude]   .claude/rules  .claude/skills  .claude/agents",
                "             .agents/rules/local preserved",
                "             creds.json left as-is",
                "",
                "  [codex]    AGENTS.md  .codex/rules  .agents/skills  .codex/agents",
                "             .agents/rules/local scaffolded",
                "",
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
        let lines = report_lines("dvcfg-1", None, &[Agent::Zed], &reports);
        assert_eq!(lines[2], "  [zed]   .agents/rules");
    }

    #[cfg(unix)]
    fn claude_rules_releases(fixture: &Path) -> crate::releases::Releases {
        // fixture bundle → claude.tar.gz with the top-level kinds layout
        let bundle = fixture.join("bundle");
        std::fs::create_dir_all(bundle.join("rules")).unwrap();
        std::fs::write(bundle.join("rules/general.md"), "new rule").unwrap();
        std::fs::write(bundle.join("ecosystems.json"), EMPTY_MANIFEST).unwrap();
        let fixtures = fixture.join("assets");
        std::fs::create_dir(&fixtures).unwrap();
        let status = std::process::Command::new("tar")
            .args(["-czf"])
            .arg(fixtures.join("claude.tar.gz"))
            .args(["-C"])
            .arg(&bundle)
            .args(["rules", "ecosystems.json"])
            .status()
            .unwrap();
        assert!(status.success());
        let tarball_bytes = std::fs::read(fixtures.join("claude.tar.gz")).unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            format!("{}  claude.tar.gz\n", sha256_hex(&tarball_bytes)),
        )
        .unwrap();

        crate::releases::Releases::at(&crate::test_server::serve(fixtures, Some("v2099.0.0")))
    }

    /// Writes `name.tar.gz` into `assets` holding `rules/general.md` and the
    /// given manifest.
    fn write_tarball(fixture: &Path, assets: &Path, name: &str, manifest: &str) {
        let bundle = fixture.join(format!("{name}-bundle"));
        std::fs::create_dir_all(bundle.join("rules")).unwrap();
        std::fs::write(bundle.join("rules/general.md"), "new rule").unwrap();
        std::fs::write(bundle.join("ecosystems.json"), manifest).unwrap();
        std::fs::create_dir_all(assets).unwrap();
        let status = std::process::Command::new("tar")
            .args(["-czf"])
            .arg(assets.join(format!("{name}.tar.gz")))
            .args(["-C"])
            .arg(&bundle)
            .args(["rules", "ecosystems.json"])
            .status()
            .unwrap();
        assert!(status.success());
    }

    /// Writes checksums.txt for the named tarballs already in `assets`.
    fn write_checksums(assets: &Path, names: &[&str]) {
        let lines: String = names
            .iter()
            .map(|name| {
                let bytes = std::fs::read(assets.join(format!("{name}.tar.gz"))).unwrap();
                format!("{}  {name}.tar.gz\n", sha256_hex(&bytes))
            })
            .collect();
        std::fs::write(assets.join("checksums.txt"), lines).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atlas_installs_a_selected_agent_end_to_end() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".claude/rules/local")).unwrap();
        std::fs::write(root.join(".claude/rules/local/mine.md"), "precious").unwrap();

        let releases = claude_rules_releases(&fixture);

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        };
        run_with_root(&args, &releases, &root, None, false).unwrap();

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
                name.starts_with(".atlas-sync-").then_some(name)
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
        let releases = claude_rules_releases(&fixture);

        let reports = super::acquire_and_install(
            &releases,
            "v2099.0.0",
            &[Agent::Claude],
            &[],
            &downloads,
            &root,
            None,
        )
        .unwrap();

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

        let releases = crate::releases::Releases::at(&crate::test_server::serve(
            fixtures.clone(),
            Some("v2099.0.0"),
        ));

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        };
        let error = run_with_root(&args, &releases, &root, None, false).unwrap_err();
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
        // a regular file where cursor's local layer should be a directory
        // makes cursor's swap fail after claude's has landed
        std::fs::create_dir_all(root.join(".cursor/rules")).unwrap();
        std::fs::write(root.join(".cursor/rules/local"), "not a directory").unwrap();

        let assets = fixture.join("assets");
        write_tarball(&fixture, &assets, "claude", EMPTY_MANIFEST);
        write_tarball(&fixture, &assets, "cursor", EMPTY_MANIFEST);
        write_checksums(&assets, &["claude", "cursor"]);
        let releases =
            crate::releases::Releases::at(&crate::test_server::serve(assets, Some("v2099.0.0")));

        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                cursor: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        };
        let error = run_with_root(&args, &releases, &root, None, false).unwrap_err();

        assert!(error.contains("claude installed"), "{error}");
        assert!(
            error.contains("local rules path is not a directory"),
            "{error}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    fn rust_only_args() -> AtlasArgs {
        AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags {
                rust: true,
                ..Default::default()
            },
        }
    }

    #[cfg(unix)]
    fn two_harness_releases(fixture: &Path) -> crate::releases::Releases {
        let assets = fixture.join("assets");
        write_tarball(fixture, &assets, "claude", EMPTY_MANIFEST);
        write_tarball(fixture, &assets, "cursor", EMPTY_MANIFEST);
        write_checksums(&assets, &["claude", "cursor"]);
        crate::releases::Releases::at(&crate::test_server::serve(assets, Some("v2099.0.0")))
    }

    #[cfg(unix)]
    #[test]
    fn atlas_records_the_attempted_ecosystems_after_a_mid_run_failure() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".cursor/rules")).unwrap();
        std::fs::write(root.join(".cursor/rules/local"), "not a directory").unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &RepoConfig {
                release: "v2099.0.0".into(),
                harnesses: vec!["claude".into(), "cursor".into()],
                ecosystems: Some(vec!["go".into()]),
            },
        )
        .unwrap();
        let releases = two_harness_releases(&fixture);

        let error = run_with_root(&rust_only_args(), &releases, &root, None, false).unwrap_err();

        assert!(error.contains("claude installed"), "{error}");
        let saved: RepoConfig = config::load(&root.join(config::REPO_DIR)).unwrap().unwrap();
        assert_eq!(saved.release, "", "{saved:?}");
        assert_eq!(
            saved.ecosystems,
            Some(vec!["rust".to_string()]),
            "{saved:?}"
        );
        assert_eq!(saved.harnesses, ["claude", "cursor"]);

        // the next flagless sync must retry, not short-circuit or widen to every ecosystem
        std::fs::remove_file(root.join(".cursor/rules/local")).unwrap();
        run_with_root(&claude_only_unflagged(), &releases, &root, None, false).unwrap();
        let retried: RepoConfig = config::load(&root.join(config::REPO_DIR)).unwrap().unwrap();
        assert_eq!(retried.release, "v2099.0.0", "{retried:?}");
        assert_eq!(
            retried.ecosystems,
            Some(vec!["rust".to_string()]),
            "{retried:?}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    fn claude_only_unflagged() -> AtlasArgs {
        AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags::default(),
        }
    }

    #[cfg(unix)]
    #[test]
    fn atlas_records_the_attempted_ecosystems_when_the_only_harness_fails_partway() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".cursor/rules")).unwrap();
        std::fs::write(root.join(".cursor/rules/local"), "not a directory").unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &RepoConfig {
                release: "v2099.0.0".into(),
                harnesses: vec!["cursor".into()],
                ecosystems: Some(vec!["go".into()]),
            },
        )
        .unwrap();
        let releases = two_harness_releases(&fixture);

        run_with_root(&rust_only_args(), &releases, &root, None, false).unwrap_err();

        let saved: RepoConfig = config::load(&root.join(config::REPO_DIR)).unwrap().unwrap();
        assert_eq!(saved.release, "", "{saved:?}");
        assert_eq!(
            saved.ecosystems,
            Some(vec!["rust".to_string()]),
            "{saved:?}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn atlas_reports_a_record_write_failure_after_a_mid_run_failure() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".cursor/rules")).unwrap();
        std::fs::write(root.join(".cursor/rules/local"), "not a directory").unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &RepoConfig {
                release: "v2099.0.0".into(),
                harnesses: vec!["cursor".into()],
                ecosystems: Some(vec!["go".into()]),
            },
        )
        .unwrap();
        let real_record = fixture.join("real-record.json");
        let record_path = root.join(config::REPO_DIR).join(config::FILE_NAME);
        std::fs::rename(&record_path, &real_record).unwrap();
        // load follows the link but the atomic write refuses it, so only the save fails
        std::os::unix::fs::symlink(&real_record, &record_path).unwrap();
        let releases = two_harness_releases(&fixture);

        let error = run_with_root(&rust_only_args(), &releases, &root, None, false).unwrap_err();

        assert!(
            error.contains("local rules path is not a directory"),
            "{error}"
        );
        assert!(
            error.contains("also failed to save .agents/atlas/.atlas.config.json"),
            "{error}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    fn recorded(release: &str, harnesses: &[&str]) -> RepoConfig {
        RepoConfig {
            release: release.into(),
            harnesses: harnesses.iter().map(|name| name.to_string()).collect(),
            ecosystems: Some(vec![]),
        }
    }

    fn claude_only() -> AtlasArgs {
        AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        }
    }

    fn current_repo(fixture: &Path) -> PathBuf {
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".claude/rules")).unwrap();
        std::fs::write(root.join(".claude/rules/general.md"), "mine").unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2099.0.0", &["claude"]),
        )
        .unwrap();
        root
    }

    #[cfg(unix)]
    #[test]
    fn sync_does_nothing_when_the_record_is_current() {
        let fixture = fixture_dir();
        let root = current_repo(&fixture);
        let before = std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap();
        let releases = claude_rules_releases(&fixture);
        let args = AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags::default(),
        };

        run_with_root(&args, &releases, &root, None, false).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "mine"
        );
        assert_eq!(
            std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap(),
            before
        );
        let leftovers: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                name.starts_with(".atlas-sync-").then_some(name)
            })
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_with_flags_reinstalls_even_when_current() {
        let fixture = fixture_dir();
        let root = current_repo(&fixture);
        let releases = claude_rules_releases(&fixture);

        run_with_root(&claude_only(), &releases, &root, None, false).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        assert_eq!(
            config::load::<RepoConfig>(&root.join(config::REPO_DIR)).unwrap(),
            Some(recorded("v2099.0.0", &["claude"]))
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_writes_the_record_after_installing() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let releases = claude_rules_releases(&fixture);

        run_with_root(&claude_only(), &releases, &root, None, false).unwrap();

        assert_eq!(
            config::load::<RepoConfig>(&root.join(config::REPO_DIR)).unwrap(),
            Some(recorded("v2099.0.0", &["claude"]))
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_reuses_recorded_harnesses_without_prompting() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2000.0.0", &["claude"]),
        )
        .unwrap();
        let releases = claude_rules_releases(&fixture);
        let args = AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags::default(),
        };

        run_with_root(&args, &releases, &root, None, false).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        assert_eq!(
            config::load::<RepoConfig>(&root.join(config::REPO_DIR)).unwrap(),
            Some(recorded("v2099.0.0", &["claude"]))
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_flags_replace_the_recorded_harnesses() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2000.0.0", &["claude", "codex"]),
        )
        .unwrap();
        let releases = claude_rules_releases(&fixture);

        run_with_root(&claude_only(), &releases, &root, None, false).unwrap();

        let saved = config::load::<RepoConfig>(&root.join(config::REPO_DIR))
            .unwrap()
            .unwrap();
        assert_eq!(saved.harnesses, ["claude"]);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_keeps_the_record_on_a_failed_install() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2000.0.0", &["claude"]),
        )
        .unwrap();
        let before = std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap();
        let fixtures = fixture.join("assets");
        std::fs::create_dir(&fixtures).unwrap();
        std::fs::write(fixtures.join("claude.tar.gz"), "tampered bytes").unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            "0000000000000000000000000000000000000000000000000000000000000000  claude.tar.gz\n",
        )
        .unwrap();
        let releases =
            crate::releases::Releases::at(&crate::test_server::serve(fixtures, Some("v2099.0.0")));

        let error = run_with_root(&claude_only(), &releases, &root, None, false).unwrap_err();

        assert!(error.contains("checksum mismatch"), "{error}");
        assert_eq!(
            std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap(),
            before
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_writes_nothing_when_a_later_tarball_fails_to_extract() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2000.0.0", &["claude"]),
        )
        .unwrap();
        let before = std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap();

        let assets = fixture.join("assets");
        write_tarball(&fixture, &assets, "claude", EMPTY_MANIFEST);
        // checksum-valid but corrupt, so it fails when its stage is extracted
        std::fs::write(assets.join("cursor.tar.gz"), "not a real tarball").unwrap();
        write_checksums(&assets, &["claude", "cursor"]);
        let releases =
            crate::releases::Releases::at(&crate::test_server::serve(assets, Some("v2099.0.0")));
        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                cursor: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        };

        let error = run_with_root(&args, &releases, &root, None, false).unwrap_err();

        assert!(
            error.contains("tar extraction failed for cursor.tar.gz"),
            "{error}"
        );
        assert!(!error.contains("claude installed"), "{error}");
        assert!(!root.join(".claude/rules/general.md").exists());
        assert_eq!(
            std::fs::read(root.join(config::REPO_DIR).join(config::FILE_NAME)).unwrap(),
            before
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_ecosystem_flags_replace_the_recorded_ecosystems() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let mut record = recorded("v2000.0.0", &["claude"]);
        record.ecosystems = Some(vec!["go".into()]);
        config::save(&root.join(config::REPO_DIR), &record).unwrap();
        let releases = claude_rules_releases(&fixture);
        let args = AtlasArgs {
            ecosystems: EcosystemFlags {
                rust: true,
                ..Default::default()
            },
            ..claude_only()
        };

        run_with_root(&args, &releases, &root, None, false).unwrap();

        let saved = config::load::<RepoConfig>(&root.join(config::REPO_DIR))
            .unwrap()
            .unwrap();
        assert_eq!(saved.ecosystems, Some(vec!["rust".to_string()]));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_treats_an_old_record_as_every_ecosystem_and_reinstalls() {
        let fixture = fixture_dir();
        let root = current_repo(&fixture);
        std::fs::write(
            root.join(config::REPO_DIR).join(config::FILE_NAME),
            r#"{"release":"v2099.0.0","harnesses":["claude"]}"#,
        )
        .unwrap();
        let releases = claude_rules_releases(&fixture);
        let args = AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags::default(),
        };

        run_with_root(&args, &releases, &root, None, false).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        let saved = config::load::<RepoConfig>(&root.join(config::REPO_DIR))
            .unwrap()
            .unwrap();
        assert_eq!(saved.ecosystems, Some(names(&ALL)));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_reinstalls_when_only_the_ecosystems_change() {
        let fixture = fixture_dir();
        let root = current_repo(&fixture);
        let releases = claude_rules_releases(&fixture);
        let args = AtlasArgs {
            harnesses: HarnessFlags::default(),
            ecosystems: EcosystemFlags {
                go: true,
                ..Default::default()
            },
        };

        run_with_root(&args, &releases, &root, None, false).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        let saved = config::load::<RepoConfig>(&root.join(config::REPO_DIR))
            .unwrap()
            .unwrap();
        assert_eq!(saved.ecosystems, Some(vec!["go".to_string()]));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_fails_before_any_swap_on_a_bad_manifest_in_a_later_tarball() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let assets = fixture.join("assets");
        write_tarball(&fixture, &assets, "claude", EMPTY_MANIFEST);
        write_tarball(
            &fixture,
            &assets,
            "cursor",
            r#"{"ecosystems":{"typescript":[],"react":[],"go":["rules/missing.md"],"rust":[],"db":[],"lua":[]}}"#,
        );
        write_checksums(&assets, &["claude", "cursor"]);
        let releases =
            crate::releases::Releases::at(&crate::test_server::serve(assets, Some("v2099.0.0")));
        let args = AtlasArgs {
            harnesses: HarnessFlags {
                claude: true,
                cursor: true,
                ..Default::default()
            },
            ecosystems: EcosystemFlags::default(),
        };

        let error = run_with_root(&args, &releases, &root, None, false).unwrap_err();

        assert!(error.contains("cursor.tar.gz"), "{error}");
        assert!(error.contains("missing path"), "{error}");
        assert!(!root.join(".claude/rules/general.md").exists());
        assert!(!root.join(config::REPO_DIR).exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_reports_a_record_write_failure_after_installing() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        config::save(
            &root.join(config::REPO_DIR),
            &recorded("v2000.0.0", &["claude"]),
        )
        .unwrap();
        let real_record = fixture.join("real-record.json");
        std::fs::rename(
            root.join(config::REPO_DIR).join(config::FILE_NAME),
            &real_record,
        )
        .unwrap();
        // load follows the link but the atomic write refuses it, so only the save fails
        std::os::unix::fs::symlink(
            &real_record,
            root.join(config::REPO_DIR).join(config::FILE_NAME),
        )
        .unwrap();
        let releases = claude_rules_releases(&fixture);

        let error = run_with_root(&claude_only(), &releases, &root, None, false).unwrap_err();

        assert!(error.contains("must be a regular file"), "{error}");
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn sync_fails_on_a_malformed_record_before_the_network() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(config::REPO_DIR)).unwrap();
        std::fs::write(
            root.join(config::REPO_DIR).join(config::FILE_NAME),
            "{ not json",
        )
        .unwrap();
        let empty = fixture.join("empty");
        std::fs::create_dir(&empty).unwrap();
        let releases = crate::releases::Releases::at(&crate::test_server::serve(empty, None));

        let error = run_with_root(&claude_only(), &releases, &root, None, false).unwrap_err();

        assert!(
            error.starts_with("failed to parse ./.agents/atlas/.atlas.config.json"),
            "{error}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn report_header_shows_the_previous_release() {
        console::set_colors_enabled(false);
        let agents = [Agent::Zed];
        let reports = [swap(&[".agents/rules"], LocalLayer::Scaffolded, &[])];

        assert_eq!(
            report_lines("v2", Some("v1"), &agents, &reports)[0],
            "v1 → v2"
        );
        assert_eq!(
            report_lines("v2", Some("v2"), &agents, &reports)[0],
            "installed v2"
        );
        assert_eq!(
            report_lines("v2", None, &agents, &reports)[0],
            "installed v2"
        );
    }

    fn config_at(release: &str) -> AtlasConfig {
        AtlasConfig {
            release: release.into(),
            harnesses: Vec::new(),
            ecosystems: None,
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

        assert_eq!(warnings, ["global agents at atlas-1; run atlas upgrade"]);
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
