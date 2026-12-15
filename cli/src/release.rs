use crate::config::AtlasConfig;
use crate::gh::Gh;
use crate::swap::{Agent, ALL};
use crate::upgrade::{latest_tag, verify_checksum};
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

pub(crate) fn agent_style(agent: Agent) -> console::Style {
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
    let picked = dialoguer::MultiSelect::new()
        .with_prompt("agents to install (space to toggle, enter to confirm)")
        .items(&labels)
        .defaults(&defaults)
        .interact()
        .map_err(|error| format!("selection failed: {error}"))?;
    Ok(picked.into_iter().map(|index| ALL[index]).collect())
}

pub(crate) fn preselection(config: Option<&AtlasConfig>) -> Vec<Agent> {
    config
        .map(|config| {
            config
                .harnesses
                .iter()
                .filter_map(|name| Agent::from_name(name))
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn agent_release(tags: &[String]) -> Option<&str> {
    latest_tag(tags, "v")
}

/// fetches and checksum-verifies each tarball into `downloads`, which must
/// already exist; the ok value is the release tag
pub(crate) fn download(gh: &Gh, agents: &[Agent], downloads: &Path) -> Result<String, String> {
    gh.ensure_ready()?;
    let tags = gh.release_tags()?;
    let tag = agent_release(&tags)
        .ok_or("no v* release found on ekkolyth/atlas — cut one with the release workflow")?
        .to_string();

    gh.download_release(&tag, "checksums.txt", downloads)?;
    let checksums = std::fs::read_to_string(downloads.join("checksums.txt"))
        .map_err(|error| format!("failed to read checksums.txt: {error}"))?;

    for agent in agents {
        let tarball = agent.tarball();
        gh.download_release(&tag, &tarball, downloads)?;
        let data = std::fs::read(downloads.join(&tarball))
            .map_err(|error| format!("failed to read {tarball}: {error}"))?;
        verify_checksum(&checksums, &tarball, &data)?;
    }
    Ok(tag)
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
    use super::{agent_release, preselection, HarnessFlags};
    use crate::config::AtlasConfig;
    use crate::swap::Agent;
    use std::collections::BTreeMap;

    fn tags(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn agent_release_picks_the_newest_v_tag() {
        let tags = tags(&["v0.2.0", "v0.1.9"]);
        assert_eq!(agent_release(&tags), Some("v0.2.0"));
    }

    #[test]
    fn agent_release_ignores_ekko_os_era_tags() {
        let found = tags(&["atlas-v0.1.4", "dvcfg-20260814-100000"]);
        assert_eq!(agent_release(&found), None);
        assert_eq!(agent_release(&[]), None);
    }

    #[test]
    fn preselection_maps_recorded_harnesses() {
        let config = AtlasConfig {
            release: "atlas-1".into(),
            harnesses: vec!["codex".into(), "vim".into(), "claude".into()],
            installed: BTreeMap::new(),
        };
        assert_eq!(
            preselection(Some(&config)),
            vec![Agent::Codex, Agent::Claude]
        );
        assert_eq!(preselection(None), Vec::<Agent>::new());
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
}
