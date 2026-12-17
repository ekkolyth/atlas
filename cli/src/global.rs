use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::valid_entry_name;
use crate::home::tilde;
use crate::swap::{sync_dir, Agent};

const STAGING_PREFIX: &str = ".atlas-staging-";
// left behind by interrupted installs from before the rename
const LEGACY_STAGING_PREFIX: &str = ".ekko-cfg-";

pub struct Destination {
    pub payload: &'static str,
    pub path: &'static str,
}

const CLAUDE_SKILLS: Destination = Destination {
    payload: "skills",
    path: ".claude/skills",
};
const CLAUDE_AGENTS: Destination = Destination {
    payload: "agents",
    path: ".claude/agents",
};
const SHARED_SKILLS: Destination = Destination {
    payload: "skills",
    path: ".agents/skills",
};
const CODEX_AGENTS: Destination = Destination {
    payload: "agents",
    path: ".codex/agents",
};
const OPENCODE_AGENTS: Destination = Destination {
    payload: "agents",
    path: ".config/opencode/agents",
};
const OPENCODE_COMMANDS: Destination = Destination {
    payload: "commands",
    path: ".config/opencode/commands",
};

pub fn destinations(agent: Agent) -> &'static [Destination] {
    match agent {
        Agent::Claude => &[CLAUDE_SKILLS, CLAUDE_AGENTS],
        Agent::Codex => &[SHARED_SKILLS, CODEX_AGENTS],
        Agent::Opencode => &[SHARED_SKILLS, OPENCODE_AGENTS, OPENCODE_COMMANDS],
        Agent::Cursor | Agent::Zed => &[SHARED_SKILLS],
        Agent::Copilot => &[],
    }
}

#[derive(Default, Debug)]
pub struct GlobalReport {
    pub installed: BTreeMap<String, Vec<String>>,
    pub removed: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug)]
pub struct GlobalFailure {
    pub partial: GlobalReport,
    /// label of the destination the install stopped in
    pub failed: String,
    pub error: String,
}

pub fn labels(agent: Agent) -> Vec<String> {
    destinations(agent)
        .iter()
        .map(|destination| format!("~/{}", destination.path))
        .collect()
}

pub fn install_global(
    stages: &[(Agent, PathBuf)],
    home: &Path,
    previous: &BTreeMap<String, Vec<String>>,
) -> Result<GlobalReport, GlobalFailure> {
    let mut report = GlobalReport::default();
    let mut visited = BTreeSet::new();
    for (agent, _) in stages {
        for destination in destinations(*agent) {
            if !visited.insert(destination.path) {
                continue;
            }
            let source = stages
                .iter()
                .flat_map(|(stage_agent, stage)| {
                    destinations(*stage_agent)
                        .iter()
                        .filter(|candidate| candidate.path == destination.path)
                        .map(move |candidate| stage.join(candidate.payload))
                })
                .find(|payload_dir| payload_dir.is_dir());
            if let Err(error) = install_destination(
                source.as_deref(),
                destination.path,
                home,
                previous,
                &mut report,
            ) {
                return Err(GlobalFailure {
                    partial: report,
                    failed: format!("~/{}", destination.path),
                    error,
                });
            }
        }
    }
    Ok(report)
}

fn install_destination(
    source: Option<&Path>,
    path: &str,
    home: &Path,
    previous: &BTreeMap<String, Vec<String>>,
    report: &mut GlobalReport,
) -> Result<(), String> {
    let target = home.join(path);
    let label = tilde(&target, home);
    let recorded = previous.get(&label).map(Vec::as_slice).unwrap_or_default();
    let mut landed = Landed::default();

    let result = write_and_retire(source, &target, &label, recorded, &mut landed, report);
    // entries that landed before a failure stay recorded, so a later run can
    // still retire them
    let landed_nothing = result.is_err() && landed.shipped.is_empty() && landed.retired.is_empty();
    let mut owned = landed.shipped;
    if result.is_err() {
        owned.extend(
            recorded
                .iter()
                .filter(|name| !landed.retired.contains(name))
                .cloned(),
        );
    }
    owned.sort();
    owned.dedup();
    if !landed_nothing {
        report.installed.insert(label, owned);
    }
    result
}

#[derive(Default)]
struct Landed {
    shipped: Vec<String>,
    retired: Vec<String>,
}

fn write_and_retire(
    source: Option<&Path>,
    target: &Path,
    label: &str,
    recorded: &[String],
    landed: &mut Landed,
    report: &mut GlobalReport,
) -> Result<(), String> {
    if target.is_dir() {
        remove_leftover_staging(target)
            .map_err(|error| format!("failed to clear staging in {label}: {error}"))?;
    }

    if let Some(source) = source {
        fs::create_dir_all(target).map_err(|error| format!("failed to create {label}: {error}"))?;
        let mut entries = fs::read_dir(source)
            .map_err(|error| format!("failed to read {}: {error}", source.display()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("failed to read directory entry: {error}"))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let entry_label = format!("{label}/{name}");
            write_entry(&entry.path(), target, &name, &entry_label)?;
            landed.shipped.push(name);
        }
    }

    let mut stale: Vec<&String> = recorded.iter().collect();
    stale.sort();
    for name in stale {
        if landed.shipped.contains(name) || !valid_entry_name(name) {
            continue;
        }
        let entry_label = format!("{label}/{name}");
        let path = target.join(name);
        // another installer took the name over; its files aren't ours to delete
        if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            report.warnings.push(format!(
                "{entry_label} is now a symlink; left in place and no longer tracked"
            ));
            landed.retired.push(name.clone());
            continue;
        }
        if remove_entry(&path, &entry_label)? {
            report.removed.push(entry_label);
        }
        landed.retired.push(name.clone());
    }
    Ok(())
}

fn remove_leftover_staging(target: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(target)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(STAGING_PREFIX) || name.starts_with(LEGACY_STAGING_PREFIX) {
            remove_staging(&entry.path())?;
        }
    }
    Ok(())
}

fn write_entry(
    source: &Path,
    target_dir: &Path,
    name: &str,
    entry_label: &str,
) -> Result<(), String> {
    let file_type = fs::symlink_metadata(source)
        .map_err(|error| format!("failed to inspect {}: {error}", source.display()))?
        .file_type();
    if file_type.is_symlink() || !(file_type.is_dir() || file_type.is_file()) {
        return Err(format!("refusing non-regular shipped entry: {entry_label}"));
    }

    let destination = target_dir.join(name);
    let staging = target_dir.join(format!("{STAGING_PREFIX}{}-{name}", std::process::id()));
    let result = stage_and_swap(
        source,
        &staging,
        &destination,
        file_type.is_dir(),
        entry_label,
    );
    if result.is_err() {
        let _ = remove_staging(&staging);
    }
    result
}

fn stage_and_swap(
    source: &Path,
    staging: &Path,
    destination: &Path,
    is_dir: bool,
    entry_label: &str,
) -> Result<(), String> {
    remove_staging(staging)
        .map_err(|error| format!("failed to clear staging for {entry_label}: {error}"))?;
    if is_dir {
        sync_dir(source, staging)
            .map_err(|error| format!("failed to stage {entry_label}: {error}"))?;
    } else {
        fs::copy(source, staging)
            .map_err(|error| format!("failed to stage {entry_label}: {error}"))?;
    }
    remove_entry(destination, entry_label)?;
    fs::rename(staging, destination)
        .map_err(|error| format!("failed to install {entry_label}: {error}"))
}

fn remove_staging(staging: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(staging) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(staging),
        Ok(_) => fs::remove_file(staging),
        Err(_) => Ok(()),
    }
}

/// whether something was removed; refuses a symlink
fn remove_entry(path: &Path, entry_label: &str) -> Result<bool, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("failed to inspect {entry_label}: {error}")),
    };
    if metadata.file_type().is_symlink() {
        return Err(format!("refusing symlinked destination: {entry_label}"));
    }
    let removal = if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    removal.map_err(|error| format!("failed to remove {entry_label}: {error}"))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct Fixture(PathBuf);

    impl std::ops::Deref for Fixture {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn fixture_dir() -> Fixture {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-global-test-{}-{counter}",
            std::process::id()
        ));
        fs::create_dir(&fixture).unwrap();
        Fixture(fixture)
    }

    fn write(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn recorded(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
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

    fn claude_stage(fixture: &Path) -> PathBuf {
        let stage = fixture.join("stage-claude");
        write(&stage.join("skills/foo/SKILL.md"), "skill");
        write(&stage.join("agents/bar.md"), "agent");
        stage
    }

    #[test]
    fn claude_lands_skills_and_agents() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        let report = install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap();
        assert_eq!(
            fs::read_to_string(home.join(".claude/skills/foo/SKILL.md")).unwrap(),
            "skill"
        );
        assert_eq!(
            fs::read_to_string(home.join(".claude/agents/bar.md")).unwrap(),
            "agent"
        );
        assert_eq!(
            report.installed,
            recorded(&[
                ("~/.claude/agents", &["bar.md"]),
                ("~/.claude/skills", &["foo"])
            ])
        );
        assert!(report.removed.is_empty());
    }

    #[test]
    fn opencode_lands_commands_and_agents() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        write(&stage.join("commands/foo.md"), "c");
        write(&stage.join("agents/x.md"), "a");
        write(&stage.join("skills/foo/SKILL.md"), "s");
        install_global(&[(Agent::Opencode, stage)], &home, &BTreeMap::new()).unwrap();
        assert!(home.join(".config/opencode/commands/foo.md").is_file());
        assert!(home.join(".config/opencode/agents/x.md").is_file());
        assert!(home.join(".agents/skills/foo/SKILL.md").is_file());
    }

    #[test]
    fn codex_lands_shared_skills_and_its_agents() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        write(&stage.join("skills/foo/SKILL.md"), "s");
        write(&stage.join("agents/x.toml"), "a");
        install_global(&[(Agent::Codex, stage)], &home, &BTreeMap::new()).unwrap();
        assert!(home.join(".agents/skills/foo/SKILL.md").is_file());
        assert!(home.join(".codex/agents/x.toml").is_file());
    }

    #[test]
    fn dropped_payload_retires_its_entries() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        write(&stage.join("skills/foo/SKILL.md"), "s");
        write(&home.join(".claude/agents/bar.md"), "old");
        let report = install_global(
            &[(Agent::Claude, stage)],
            &home,
            &recorded(&[("~/.claude/agents", &["bar.md"])]),
        )
        .unwrap();
        assert!(!home.join(".claude/agents/bar.md").exists());
        assert_eq!(report.removed, vec!["~/.claude/agents/bar.md"]);
        assert_eq!(report.installed["~/.claude/agents"], Vec::<String>::new());
    }

    #[test]
    fn copilot_writes_nothing() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        fs::create_dir(&home).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("skills/foo/SKILL.md"), "s");
        let report = install_global(&[(Agent::Copilot, stage)], &home, &BTreeMap::new()).unwrap();
        assert_eq!(fs::read_dir(&home).unwrap().count(), 0);
        assert!(report.installed.is_empty());
    }

    #[test]
    fn shared_skills_written_once() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let mut stages = Vec::new();
        for (index, agent) in [Agent::Codex, Agent::Cursor, Agent::Opencode, Agent::Zed]
            .into_iter()
            .enumerate()
        {
            let stage = fixture.join(format!("stage-{index}"));
            write(&stage.join("skills/foo/SKILL.md"), &format!("body {index}"));
            stages.push((agent, stage));
        }
        let report = install_global(&stages, &home, &BTreeMap::new()).unwrap();
        assert_eq!(
            fs::read_to_string(home.join(".agents/skills/foo/SKILL.md")).unwrap(),
            "body 0"
        );
        assert_eq!(report.installed["~/.agents/skills"], vec!["foo"]);
    }

    #[test]
    fn personal_entries_survive() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        write(&home.join(".claude/skills/mine/SKILL.md"), "mine");
        install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap();
        assert_eq!(
            fs::read_to_string(home.join(".claude/skills/mine/SKILL.md")).unwrap(),
            "mine"
        );
    }

    #[test]
    fn unowned_same_name_is_overwritten() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        write(&home.join(".claude/skills/foo/OLD.md"), "old");
        install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap();
        assert!(!home.join(".claude/skills/foo/OLD.md").exists());
        assert!(home.join(".claude/skills/foo/SKILL.md").is_file());
    }

    fn retire_fixture() -> (Fixture, GlobalReport) {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        write(&stage.join("skills/foo/SKILL.md"), "s");
        write(&home.join(".claude/skills/gone/SKILL.md"), "old");
        let report = install_global(
            &[(Agent::Claude, stage)],
            &home,
            &recorded(&[("~/.claude/skills", &["foo", "gone"])]),
        )
        .unwrap();
        (fixture, report)
    }

    #[test]
    fn retired_entries_removed_in_release_mode() {
        let (fixture, report) = retire_fixture();
        let home = fixture.join("home");
        assert!(!home.join(".claude/skills/gone").exists());
        assert_eq!(report.removed, vec!["~/.claude/skills/gone"]);
    }

    #[test]
    fn failure_reports_finished_destinations() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        write(&home.join(".claude/agents"), "not a directory");
        let failure =
            install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap_err();
        assert_eq!(
            failure.partial.installed.keys().collect::<Vec<_>>(),
            vec!["~/.claude/skills"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_existing_entry_is_refused_and_staging_cleaned() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        let elsewhere = fixture.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::create_dir_all(home.join(".claude/skills")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, home.join(".claude/skills/foo")).unwrap();
        let failure =
            install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap_err();
        assert!(failure.error.contains("symlink"), "{}", failure.error);
        assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
        let leftovers: Vec<_> = fs::read_dir(home.join(".claude/skills"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(leftovers, vec![std::ffi::OsString::from("foo")]);
    }

    #[cfg(unix)]
    #[test]
    fn failure_inside_a_destination_records_entries_already_written() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        for name in ["a", "b", "c"] {
            write(&stage.join(format!("skills/{name}/SKILL.md")), "s");
        }
        let elsewhere = fixture.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::create_dir_all(home.join(".claude/skills")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, home.join(".claude/skills/b")).unwrap();
        let failure = install_global(
            &[(Agent::Claude, stage)],
            &home,
            &recorded(&[("~/.claude/skills", &["old"])]),
        )
        .unwrap_err();
        assert!(failure.error.contains("symlink"), "{}", failure.error);
        assert_eq!(
            failure.partial.installed["~/.claude/skills"],
            vec!["a", "old"]
        );
    }

    #[test]
    fn leftover_staging_entries_are_swept() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        write(
            &home.join(".claude/skills/.ekko-cfg-123-foo/SKILL.md"),
            "stale",
        );
        write(&home.join(".claude/agents/.ekko-cfg-9-bar.md"), "stale");
        write(
            &home.join(".claude/agents/.atlas-staging-7-baz.md"),
            "stale",
        );
        write(&home.join(".claude/skills/mine/SKILL.md"), "mine");
        install_global(&[(Agent::Claude, stage)], &home, &BTreeMap::new()).unwrap();
        assert!(!home.join(".claude/skills/.ekko-cfg-123-foo").exists());
        assert!(!home.join(".claude/agents/.ekko-cfg-9-bar.md").exists());
        assert!(!home.join(".claude/agents/.atlas-staging-7-baz.md").exists());
        assert!(home.join(".claude/skills/mine/SKILL.md").is_file());
    }

    #[test]
    fn removed_is_sorted_within_a_destination() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = fixture.join("stage");
        write(&stage.join("skills/keep/SKILL.md"), "s");
        for name in ["y", "b"] {
            write(&home.join(format!(".claude/skills/{name}/SKILL.md")), "old");
        }
        let report = install_global(
            &[(Agent::Claude, stage)],
            &home,
            &recorded(&[("~/.claude/skills", &["y", "b"])]),
        )
        .unwrap();
        assert_eq!(
            report.removed,
            vec!["~/.claude/skills/b", "~/.claude/skills/y"]
        );
    }

    #[test]
    fn remove_entry_propagates_stat_errors_other_than_not_found() {
        let fixture = fixture_dir();
        write(&fixture.join("file"), "x");
        let missing = fixture.join("missing");
        assert_eq!(remove_entry(&missing, "~/missing"), Ok(false));
        let error = remove_entry(&fixture.join("file/child"), "~/file/child").unwrap_err();
        assert!(error.contains("~/file/child"), "{error}");
    }

    #[test]
    fn nothing_absolute_in_report() {
        let fixture = fixture_dir();
        let home = fixture.join("home");
        let stage = claude_stage(&fixture);
        write(&home.join(".claude/skills/foo/OLD.md"), "old");
        write(&home.join(".claude/agents/gone.md"), "old");
        let report = install_global(
            &[(Agent::Claude, stage)],
            &home,
            &recorded(&[("~/.claude/agents", &["gone.md"])]),
        )
        .unwrap();
        let all: Vec<&String> = report.installed.keys().chain(&report.removed).collect();
        assert!(all.len() >= 3);
        for text in all {
            assert!(text.starts_with("~/"), "{text}");
        }
    }
}
