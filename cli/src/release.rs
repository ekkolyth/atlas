use crate::config::AtlasConfig;
use crate::ecosystem::{self, Ecosystem};
use crate::releases::Releases;
use crate::swap::{Agent, ALL};
use crate::theme;
use crate::upgrade::verify_checksum;
use std::path::{Path, PathBuf};

#[derive(clap::Args, Default, Clone)]
pub struct HarnessFlags {
    /// Claude Code
    #[arg(long)]
    pub claude: bool,
    /// Cursor
    #[arg(long)]
    pub cursor: bool,
    /// OpenCode
    #[arg(long)]
    pub opencode: bool,
    /// Codex
    #[arg(long)]
    pub codex: bool,
    /// GitHub Copilot
    #[arg(long)]
    pub copilot: bool,
    /// Zed
    #[arg(long)]
    pub zed: bool,
}

impl HarnessFlags {
    pub fn selected(&self) -> Vec<Agent> {
        let flags = [
            (self.claude, Agent::Claude),
            (self.cursor, Agent::Cursor),
            (self.opencode, Agent::Opencode),
            (self.codex, Agent::Codex),
            (self.copilot, Agent::Copilot),
            (self.zed, Agent::Zed),
        ];
        flags
            .into_iter()
            .filter_map(|(on, agent)| on.then_some(agent))
            .collect()
    }
}

#[derive(clap::Args, Default, Clone)]
pub struct EcosystemFlags {
    /// TypeScript
    #[arg(long)]
    pub typescript: bool,
    /// React (adds --typescript)
    #[arg(long)]
    pub react: bool,
    /// Go
    #[arg(long)]
    pub go: bool,
    /// Rust
    #[arg(long)]
    pub rust: bool,
    /// Databases (Convex, Postgres)
    #[arg(long)]
    pub db: bool,
    /// Lua
    #[arg(long)]
    pub lua: bool,
}

impl EcosystemFlags {
    pub fn selected(&self) -> Vec<Ecosystem> {
        let flags = [
            (self.typescript, Ecosystem::Typescript),
            (self.react, Ecosystem::React),
            (self.go, Ecosystem::Go),
            (self.rust, Ecosystem::Rust),
            (self.db, Ecosystem::Db),
            (self.lua, Ecosystem::Lua),
        ];
        let picked: Vec<Ecosystem> = flags
            .into_iter()
            .filter_map(|(on, ecosystem)| on.then_some(ecosystem))
            .collect();
        ecosystem::with_implied(&picked)
    }
}

// a mid-run failure must say which installs landed before it, not just what broke
pub(crate) fn with_completed(completed: &[&str], error: String) -> String {
    if completed.is_empty() {
        error
    } else {
        format!("{} installed; then {error}", completed.join(", "))
    }
}

pub(crate) fn prompt_agents(preselected: &[Agent]) -> Result<Vec<Agent>, String> {
    let labels: Vec<&str> = ALL.iter().map(|agent| agent.name()).collect();
    let defaults: Vec<bool> = ALL
        .iter()
        .map(|agent| preselected.contains(agent))
        .collect();
    let picked = dialoguer::MultiSelect::with_theme(&theme::Picker {
        hint: "space to toggle, enter to confirm",
    })
    .with_prompt("agents to install")
    .items(&labels)
    .defaults(&defaults)
    .interact()
    .map_err(|error| format!("selection failed: {error}"))?;
    Ok(picked.into_iter().map(|index| ALL[index]).collect())
}

pub(crate) fn preselection(config: Option<&AtlasConfig>) -> Vec<Agent> {
    config
        .map(|config| agents_named(&config.harnesses))
        .unwrap_or_default()
}

pub(crate) fn agents_named(names: &[String]) -> Vec<Agent> {
    let named: Vec<Agent> = names
        .iter()
        .filter_map(|name| Agent::from_name(name))
        .collect();
    ALL.into_iter()
        .filter(|agent| named.contains(agent))
        .collect()
}

/// fetches and checksum-verifies each tarball into `downloads`, which must
/// already exist
pub(crate) fn download(
    releases: &Releases,
    tag: &str,
    agents: &[Agent],
    downloads: &Path,
) -> Result<(), String> {
    releases.download_release(tag, "checksums.txt", downloads)?;
    let checksums = std::fs::read_to_string(downloads.join("checksums.txt"))
        .map_err(|error| format!("failed to read checksums.txt: {error}"))?;

    for agent in agents {
        let tarball = agent.tarball();
        releases.download_release(tag, &tarball, downloads)?;
        let data = std::fs::read(downloads.join(&tarball))
            .map_err(|error| format!("failed to read {tarball}: {error}"))?;
        verify_checksum(&checksums, &tarball, &data)?;
    }
    Ok(())
}

/// extracts `assets/<agent>.tar.gz` into a fresh `downloads/stage-<name>`
pub(crate) fn extract_one(
    agent: Agent,
    assets: &Path,
    downloads: &Path,
) -> Result<PathBuf, String> {
    let stage = downloads.join(format!("stage-{}", agent.name()));
    std::fs::create_dir(&stage).map_err(|error| format!("failed to create stage: {error}"))?;
    let status = std::process::Command::new("tar")
        .arg("-xzC")
        .arg(&stage)
        .arg("-f")
        .arg(assets.join(agent.tarball()))
        .status()
        .map_err(|error| format!("failed to run tar: {error}"))?;
    if !status.success() {
        return Err(format!("tar extraction failed for {}", agent.tarball()));
    }
    Ok(stage)
}

#[cfg(test)]
mod tests {
    use super::{agents_named, preselection, EcosystemFlags, HarnessFlags};
    use crate::config::AtlasConfig;
    use crate::ecosystem::{Ecosystem, ALL};
    use crate::swap::Agent;
    use std::collections::BTreeMap;

    #[test]
    fn preselection_maps_recorded_harnesses() {
        let config = AtlasConfig {
            release: "atlas-1".into(),
            harnesses: vec!["codex".into(), "vim".into(), "claude".into()],
            ecosystems: None,
            installed: BTreeMap::new(),
        };
        assert_eq!(
            preselection(Some(&config)),
            vec![Agent::Claude, Agent::Codex]
        );
        assert_eq!(preselection(None), Vec::<Agent>::new());
    }

    #[test]
    fn agents_named_follows_all_order_once_each() {
        let names = ["codex".to_string(), "claude".into(), "codex".into()];
        assert_eq!(agents_named(&names), vec![Agent::Claude, Agent::Codex]);
    }

    #[test]
    fn flags_map_to_agents() {
        let flags = HarnessFlags {
            claude: true,
            codex: true,
            ..Default::default()
        };
        assert_eq!(flags.selected(), vec![Agent::Claude, Agent::Codex]);
    }

    #[test]
    fn ecosystem_flags_map_in_fixed_order() {
        let flags = EcosystemFlags {
            go: true,
            typescript: true,
            ..Default::default()
        };
        assert_eq!(flags.selected(), vec![Ecosystem::Typescript, Ecosystem::Go]);
    }

    #[test]
    fn react_flag_adds_typescript() {
        let flags = EcosystemFlags {
            react: true,
            ..Default::default()
        };
        assert_eq!(
            flags.selected(),
            vec![Ecosystem::Typescript, Ecosystem::React]
        );
    }

    #[test]
    fn every_ecosystem_has_a_flag() {
        let flags = EcosystemFlags {
            typescript: true,
            react: true,
            go: true,
            rust: true,
            db: true,
            lua: true,
        };
        assert_eq!(flags.selected(), ALL.to_vec());
    }
}
