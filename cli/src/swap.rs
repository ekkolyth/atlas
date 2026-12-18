use std::ffi::OsStr;
use std::fs;
use std::path::Path;

#[cfg(unix)]
use rustix::fs::{mkdirat, openat, unlinkat, AtFlags, Dir, Mode, OFlags, CWD};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Agent {
    Claude,
    Cursor,
    Opencode,
    Codex,
    Copilot,
    Zed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LocalLayer {
    Scaffolded,
    Preserved,
    Mirrored,
}

pub(crate) const ALL: [Agent; 6] = [
    Agent::Claude,
    Agent::Cursor,
    Agent::Opencode,
    Agent::Codex,
    Agent::Copilot,
    Agent::Zed,
];

impl Agent {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Cursor => "cursor",
            Agent::Opencode => "opencode",
            Agent::Codex => "codex",
            Agent::Copilot => "copilot",
            Agent::Zed => "zed",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Agent> {
        ALL.into_iter().find(|agent| agent.name() == name)
    }

    pub(crate) fn tarball(self) -> String {
        format!("{}.tar.gz", self.name())
    }

    pub(crate) fn local_rules_dir(self) -> &'static str {
        ".agents/rules/local"
    }

    pub(crate) fn rules_dir(self) -> &'static str {
        match self {
            Agent::Claude => ".claude/rules",
            Agent::Cursor => ".cursor/rules",
            Agent::Copilot => ".github/instructions",
            Agent::Codex => ".codex/rules",
            Agent::Opencode => ".opencode/rules",
            Agent::Zed => ".agents/rules",
        }
    }
}

pub(crate) struct SwapReport {
    pub(crate) destinations: Vec<String>,
    pub(crate) local_layer: LocalLayer,
    pub(crate) scaffolded_creds: bool,
    pub(crate) warnings: Vec<String>,
}

pub(crate) struct SharedHome {
    pub(crate) scaffolded_creds: bool,
    pub(crate) warnings: Vec<String>,
}

pub(crate) fn install_agent(agent: Agent, stage: &Path, root: &Path) -> Result<SwapReport, String> {
    let had_shared_layer = root.join(".agents/rules/local").exists();
    let shared = scaffold_shared_home(root)?;
    let mut report = match agent {
        Agent::Claude => install_flat(agent, stage, root, ".claude", &["rules"]),
        Agent::Cursor => install_flat(agent, stage, root, ".cursor", &["rules"]),
        Agent::Zed => install_zed(stage, root),
        Agent::Opencode => install_routed(agent, stage, root, ".opencode", true),
        Agent::Codex => install_routed(agent, stage, root, ".codex", false),
        Agent::Copilot => install_copilot(agent, stage, root),
    }?;
    report.scaffolded_creds = shared.scaffolded_creds;
    if report.local_layer == LocalLayer::Scaffolded && had_shared_layer {
        report.local_layer = LocalLayer::Preserved;
    }
    for warning in shared.warnings {
        if !report.warnings.contains(&warning) {
            report.warnings.push(warning);
        }
    }
    Ok(report)
}

pub(crate) fn scaffold_shared_home(root: &Path) -> Result<SharedHome, String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("failed to create repository root: {error}"))?;
    validate_local_layer(root, ".agents/rules/local")?;
    scaffold_local_layer(&root.join(".agents/rules/local"))?;
    // Zed uses the shared rules directory, so another harness must not clear it.
    let mut warnings = Vec::new();
    if move_legacy_credentials(root)? {
        warnings.push("credentials moved from .claude/atlas/credentials".into());
    }
    let scaffolded_creds = scaffold_credentials(&root.join(".agents"))?;
    // a pre-migration repo keeps its own rules and atlas where no harness
    // installed today will look; say so on every install, not just Claude's
    if root.join(".claude/atlas").is_dir() {
        warnings.push("legacy .claude/atlas present; run /atlas-migrate".into());
    }
    if root.join(".claude/rules/local").is_dir()
        && !root.join(".agents/state/claude-local-mirror").exists()
    {
        warnings.push("legacy .claude/rules/local preserved; run /atlas-migrate".into());
    }
    Ok(SharedHome {
        scaffolded_creds,
        warnings,
    })
}

// Populated credentials never get replaced by an empty scaffold. A preexisting
// destination directory is merged only when none of its entries collide.
fn move_legacy_credentials(root: &Path) -> Result<bool, String> {
    let legacy = root.join(".claude/atlas/credentials");
    let current = root.join(".agents/atlas/credentials");
    if !legacy.is_dir()
        || (current.join("creds.json").exists() && legacy.join("creds.json").exists())
    {
        return Ok(false);
    }
    match fs::symlink_metadata(&legacy) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!(
                "refusing symlinked credentials directory: {}",
                legacy.display()
            ));
        }
        Ok(_) => {}
        Err(error) => return Err(format!("failed to inspect {}: {error}", legacy.display())),
    }
    match fs::symlink_metadata(&current) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!(
                "refusing symlinked credentials directory: {}",
                current.display()
            ));
        }
        Ok(metadata) if !metadata.is_dir() => {
            return Err(format!(
                "credentials destination is not a directory: {}",
                current.display()
            ));
        }
        Ok(_) => {
            let legacy_entries = fs::read_dir(&legacy)
                .map_err(|error| format!("failed to read {}: {error}", legacy.display()))?;
            let mut entries = Vec::new();
            for entry in legacy_entries {
                let entry = entry
                    .map_err(|error| format!("failed to read legacy credential entry: {error}"))?;
                let destination = current.join(entry.file_name());
                match fs::symlink_metadata(&destination) {
                    Ok(_) => {
                        return Err(format!(
                            "refusing to overwrite credential during migration: {}",
                            destination.display()
                        ));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(format!(
                            "failed to inspect credential destination {}: {error}",
                            destination.display()
                        ));
                    }
                }
                entries.push((entry.path(), destination));
            }
            for (source, destination) in entries {
                fs::rename(&source, &destination).map_err(|error| {
                    format!(
                        "failed to move legacy credential {} to {}: {error}",
                        source.display(),
                        destination.display()
                    )
                })?;
            }
            fs::remove_dir(&legacy)
                .map_err(|error| format!("failed to remove empty {}: {error}", legacy.display()))?;
            return Ok(true);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("failed to inspect {}: {error}", current.display())),
    }
    fs::create_dir_all(root.join(".agents/atlas"))
        .map_err(|error| format!("failed to create .agents/atlas: {error}"))?;
    fs::rename(&legacy, &current)
        .map_err(|error| format!("failed to move legacy credentials: {error}"))?;
    Ok(true)
}

fn mirror_local_layer(agent: Agent, root: &Path) -> Result<(), String> {
    if !matches!(agent, Agent::Claude | Agent::Cursor | Agent::Copilot) {
        return Ok(());
    }
    let source = root.join(".agents/rules/local");
    let destination = root.join(agent.rules_dir()).join("local");
    let staging = root.join(format!(".ekko-local-{}", agent.name()));
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|error| error.to_string())?;
    }
    fs::create_dir_all(&staging).map_err(|error| error.to_string())?;
    fn walk(source: &Path, dest: &Path, agent: Agent) -> Result<(), String> {
        for entry in fs::read_dir(source).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            let kind = entry.file_type().map_err(|error| error.to_string())?;
            if kind.is_symlink() {
                return Err(format!(
                    "refusing symlink in local rules layer: {}",
                    entry.path().display()
                ));
            }
            let target = dest.join(entry.file_name());
            if kind.is_dir() {
                fs::create_dir_all(&target).map_err(|error| error.to_string())?;
                walk(&entry.path(), &target, agent)?;
            } else if kind.is_file() && entry.path().extension().is_some_and(|ext| ext == "md") {
                let body = fs::read_to_string(entry.path()).map_err(|error| error.to_string())?;
                let output = if body.starts_with("---") {
                    body
                } else {
                    match agent {
                        Agent::Cursor => format!("---\nalwaysApply: true\n---\n{body}"),
                        Agent::Copilot => format!("---\napplyTo: '**'\n---\n{body}"),
                        _ => body,
                    }
                };
                let target = match agent {
                    Agent::Cursor => target.with_extension("mdc"),
                    Agent::Copilot => target.with_extension("instructions.md"),
                    _ => target,
                };
                fs::write(target, output).map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }
    let result = (|| {
        if agent == Agent::Copilot {
            #[cfg(unix)]
            {
                let handle = open_existing_local_layer(root, ".agents/rules/local")?
                    .ok_or("shared local rules directory disappeared")?;
                let snapshot = staging.with_extension("source");
                if snapshot.exists() {
                    fs::remove_dir_all(&snapshot).map_err(|error| error.to_string())?;
                }
                copy_open_local_dir(&handle, &snapshot)?;
                walk(&snapshot, &staging, agent)?;
                fs::remove_dir_all(snapshot).map_err(|error| error.to_string())?;
            }
            #[cfg(not(unix))]
            walk(&source, &staging, agent)?;
        } else {
            walk(&source, &staging, agent)?;
        }
        if agent == Agent::Copilot {
            sync_copilot_local_layer(&staging, root, ".github/instructions/local")
        } else {
            sync_dir(&staging, &destination)
        }
    })();
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_dir_all(staging.with_extension("source"));
    if result.is_ok() {
        let marker = root.join(format!(".agents/state/{}-local-mirror", agent.name()));
        fs::create_dir_all(marker.parent().unwrap()).map_err(|error| error.to_string())?;
        fs::write(marker, "").map_err(|error| error.to_string())?;
    }
    result
}

fn preserve_legacy_local(agent: Agent, root: &Path, legacy: &Path) -> Result<bool, String> {
    validate_local_layer(root, &format!("{}/local", agent.rules_dir()))?;
    let mirrored = root
        .join(format!(".agents/state/{}-local-mirror", agent.name()))
        .exists();
    Ok(legacy.is_dir() && !mirrored)
}

// Claude and Cursor kinds sit at the stage top level and land under one dot-dir.
fn install_flat(
    agent: Agent,
    stage: &Path,
    root: &Path,
    target_dir: &str,
    kinds: &[&str],
) -> Result<SwapReport, String> {
    let target = root.join(target_dir);
    let legacy = target.join("rules/local");
    let preserved = preserve_legacy_local(agent, root, &legacy)?;
    if preserved {
        preserve_local_rules(&legacy, &stage.join("rules/local"))?;
    }

    fs::create_dir_all(&target)
        .map_err(|error| format!("failed to create {target_dir}: {error}"))?;
    let mut destinations = Vec::new();
    // Only the named kinds. `atlas` is deliberately absent and must never be added.
    for kind in kinds {
        let source = stage.join(kind);
        if source.is_dir() {
            let destination = target.join(kind);
            sync_dir(&source, &destination)?;
            destinations.push(format!("{target_dir}/{kind}"));
        }
    }

    if !preserved {
        mirror_local_layer(agent, root)?;
    }

    Ok(SwapReport {
        destinations,
        local_layer: if preserved {
            LocalLayer::Preserved
        } else {
            LocalLayer::Mirrored
        },
        scaffolded_creds: false,
        warnings: if preserved {
            vec![format!(
                "legacy {}/local preserved; run /atlas-migrate",
                agent.rules_dir()
            )]
        } else {
            Vec::new()
        },
    })
}

// Zed takes the first project instruction file it finds, in this order, so
// any of these sitting at the root means our AGENTS.md is never read.
const ZED_SHADOWING_FILES: [&str; 6] = [
    ".rules",
    ".cursorrules",
    ".windsurfrules",
    ".clinerules",
    ".github/copilot-instructions.md",
    "AGENT.md",
];

fn install_zed(stage: &Path, root: &Path) -> Result<SwapReport, String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("failed to create {}: {error}", root.display()))?;

    let mut destinations = Vec::new();

    let router = stage.join("rules/AGENTS.md");
    if router.is_file() {
        let temporary = root.join("AGENTS.md.tmp");
        fs::copy(&router, &temporary)
            .map_err(|error| format!("failed to stage AGENTS.md: {error}"))?;
        fs::rename(&temporary, root.join("AGENTS.md"))
            .map_err(|error| format!("failed to replace AGENTS.md: {error}"))?;
        destinations.push("AGENTS.md".into());
    }

    let rules = stage.join("rules/rules");
    if rules.is_dir() {
        sync_dir_except(
            &rules,
            &root.join(".agents/rules"),
            Some(OsStr::new("local")),
        )?;
        destinations.push(".agents/rules".to_string());
    }

    let warnings: Vec<String> = ZED_SHADOWING_FILES
        .iter()
        .filter(|name| root.join(name).exists())
        .map(|name| format!("AGENTS.md shadowed by {name} — Zed reads that first"))
        .collect();

    Ok(SwapReport {
        destinations,
        local_layer: LocalLayer::Scaffolded,
        scaffolded_creds: false,
        warnings,
    })
}

// opencode / codex: router at rules/AGENTS.md, rules nested at rules/rules/,
// only opencode installs a config file.
fn install_routed(
    agent: Agent,
    stage: &Path,
    root: &Path,
    agents_dir: &str,
    with_config: bool,
) -> Result<SwapReport, String> {
    // AGENTS.md writes directly under root below; unlike install_flat/install_copilot,
    // nothing here routes through create_dir_all first, so root has to exist explicitly.
    fs::create_dir_all(root)
        .map_err(|error| format!("failed to create {}: {error}", root.display()))?;

    let runtime = root.join(agents_dir);

    let mut destinations = Vec::new();
    let mut warnings = Vec::new();

    let router = stage.join("rules/AGENTS.md");
    if router.is_file() {
        let temporary = root.join("AGENTS.md.tmp");
        fs::copy(&router, &temporary)
            .map_err(|error| format!("failed to stage AGENTS.md: {error}"))?;
        fs::rename(&temporary, root.join("AGENTS.md"))
            .map_err(|error| format!("failed to replace AGENTS.md: {error}"))?;
        destinations.push("AGENTS.md".into());
    }

    let rules = stage.join("rules/rules");
    if rules.is_dir() {
        let dest = runtime.join("rules");
        if agent == Agent::Codex {
            stage_codex_policies(&dest, &rules)?;
        }
        sync_dir(&rules, &dest)?;
        destinations.push(format!("{agents_dir}/rules"));
    }

    if with_config {
        let config = stage.join("config/opencode.json");
        if config.is_file() {
            fs::create_dir_all(&runtime)
                .map_err(|error| format!("failed to create {agents_dir}: {error}"))?;
            match install_opencode_config(&config, &runtime.join("opencode.json"))? {
                Some(warning) => warnings.push(warning),
                None => destinations.push(".opencode/opencode.json".into()),
            }
        }
    }

    Ok(SwapReport {
        destinations,
        local_layer: LocalLayer::Scaffolded,
        scaffolded_creds: false,
        warnings,
    })
}

// `.opencode/opencode.json` is also where OpenCode users keep their own project
// config (models, MCP servers), so a file that is not ours is never replaced
fn install_opencode_config(shipped: &Path, destination: &Path) -> Result<Option<String>, String> {
    let wanted =
        fs::read(shipped).map_err(|error| format!("failed to read opencode.json: {error}"))?;
    match fs::read(destination) {
        Ok(existing) if existing == wanted => return Ok(None),
        Ok(_) => {
            return Ok(Some(
                ".opencode/opencode.json exists with your own settings — left as-is; add the \
                 shipped `instructions` entries to it by hand"
                    .into(),
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("failed to read {}: {error}", destination.display())),
    }
    let temporary = destination.with_file_name(format!(
        ".atlas-staging-{}-opencode.json",
        std::process::id()
    ));
    fs::write(&temporary, &wanted)
        .map_err(|error| format!("failed to stage opencode.json: {error}"))?;
    fs::rename(&temporary, destination)
        .map_err(|error| format!("failed to install opencode.json: {error}"))?;
    Ok(None)
}

fn stage_codex_policies(existing: &Path, staged: &Path) -> Result<(), String> {
    if !existing.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(existing).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if kind.is_symlink() {
            return Err(format!(
                "refusing symlink in Codex rules: {}",
                entry.path().display()
            ));
        }
        let target = staged.join(entry.file_name());
        if kind.is_dir() {
            stage_codex_policies(&entry.path(), &target)?;
        } else if kind.is_file()
            && entry.path().extension().is_some_and(|ext| ext == "rules")
            && !target.exists()
        {
            // a directory is staged only when it holds a file to keep, so a deselected
            // ecosystem's emptied directory is not recreated
            fs::create_dir_all(staged).map_err(|error| error.to_string())?;
            fs::copy(entry.path(), target).map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn install_copilot(agent: Agent, stage: &Path, root: &Path) -> Result<SwapReport, String> {
    validate_local_layer(root, agent.local_rules_dir())?;
    let source = stage.join("rules");
    let stage_has_rules = source.is_dir();
    let preserved = preserve_legacy_local(agent, root, &root.join(".github/instructions/local"))?;
    if !stage_has_rules {
        if !preserved {
            mirror_local_layer(agent, root)?;
        }
        return Ok(SwapReport {
            destinations: Vec::new(),
            local_layer: if preserved {
                LocalLayer::Preserved
            } else {
                LocalLayer::Mirrored
            },
            scaffolded_creds: false,
            warnings: if preserved {
                vec![format!(
                    "legacy {}/local preserved; run /atlas-migrate",
                    agent.rules_dir()
                )]
            } else {
                Vec::new()
            },
        });
    }
    fs::create_dir_all(root.join(".github"))
        .map_err(|error| format!("failed to create .github: {error}"))?;
    let instructions = root.join(".github/instructions");
    sync_dir_except(&source, &instructions, Some(OsStr::new("local")))?;
    if preserved {
        let local = root.join(".github/instructions/local");
        run_before_destination_use(&local);
        validate_local_layer(root, ".github/instructions/local")?;
    } else {
        mirror_local_layer(agent, root)?;
    }
    Ok(SwapReport {
        destinations: vec![".github/instructions".into()],
        local_layer: if preserved {
            LocalLayer::Preserved
        } else {
            LocalLayer::Mirrored
        },
        scaffolded_creds: false,
        warnings: if preserved {
            vec![format!(
                "legacy {}/local preserved; run /atlas-migrate",
                agent.rules_dir()
            )]
        } else {
            Vec::new()
        },
    })
}

fn validate_local_layer(root: &Path, local_rules_dir: &str) -> Result<(), String> {
    let mut current = root.to_path_buf();
    validate_directory(&current)?;
    for component in Path::new(local_rules_dir).components() {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(format!(
                    "refusing symlinked local rules path: {}",
                    current.display()
                ));
            }
            Ok(_) => {
                return Err(format!(
                    "local rules path is not a directory: {}",
                    current.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                return Err(format!("failed to inspect {}: {error}", current.display()));
            }
        }
    }
    Ok(())
}

fn validate_directory(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("failed to inspect {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() {
        return Err(format!("refusing symlinked directory: {}", path.display()));
    }
    if !metadata.file_type().is_dir() {
        return Err(format!("expected directory: {}", path.display()));
    }
    Ok(())
}

fn preserve_local_rules(existing: &Path, into_stage: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(existing) {
        Ok(metadata) if metadata.file_type().is_dir() => {}
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!(
                "refusing symlinked local rules layer: {}",
                existing.display()
            ));
        }
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!("failed to inspect {}: {error}", existing.display()));
        }
    }
    fs::create_dir_all(into_stage)
        .map_err(|error| format!("failed to stage rules/local: {error}"))?;
    copy_dir(existing, into_stage)?;
    Ok(true)
}

// preserve_local_rules runs before the sync and copies an existing layer into
// the stage so sync_dir puts it back. This runs after, and is the only thing
// that creates one where a repo has none.
fn scaffold_local_layer(local: &Path) -> Result<(), String> {
    if local.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(local)
        .map_err(|error| format!("failed to scaffold {}: {error}", local.display()))
}

pub(crate) fn sync_dir(source: &Path, destination: &Path) -> Result<(), String> {
    sync_dir_except(source, destination, None)
}

fn sync_dir_except(
    source: &Path,
    destination: &Path,
    excluded: Option<&OsStr>,
) -> Result<(), String> {
    if let Ok(metadata) = fs::symlink_metadata(destination) {
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "refusing symlinked destination: {}",
                destination.display()
            ));
        }
    }
    run_before_destination_use(destination);
    if destination.exists() && !destination.is_dir() {
        fs::remove_file(destination)
            .map_err(|error| format!("failed to clear {}: {error}", destination.display()))?;
    }
    fs::create_dir_all(destination)
        .map_err(|error| format!("failed to create {}: {error}", destination.display()))?;

    for entry in fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?
    {
        let entry = entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
        if excluded.is_some_and(|name| entry.file_name() == name) {
            continue;
        }
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", source_path.display()))?;

        if file_type.is_symlink() {
            return Err(format!(
                "refusing symlinked source: {}",
                source_path.display()
            ));
        }
        if file_type.is_dir() {
            sync_dir_except(&source_path, &destination_path, None)?;
        } else if file_type.is_file() {
            if let Ok(metadata) = fs::symlink_metadata(&destination_path) {
                if metadata.file_type().is_symlink() {
                    return Err(format!(
                        "refusing symlinked destination: {}",
                        destination_path.display()
                    ));
                }
            }
            if destination_path.is_dir() {
                fs::remove_dir_all(&destination_path).map_err(|error| {
                    format!("failed to clear {}: {error}", destination_path.display())
                })?;
            }
            let temporary = destination_path.with_file_name(format!(
                ".atlas-staging-{}-{}",
                std::process::id(),
                entry.file_name().to_string_lossy()
            ));
            fs::copy(&source_path, &temporary).map_err(|error| {
                format!("failed to stage {}: {error}", destination_path.display())
            })?;
            fs::set_permissions(
                &temporary,
                fs::metadata(&source_path)
                    .map_err(|error| format!("failed to read {}: {error}", source_path.display()))?
                    .permissions(),
            )
            .map_err(|error| {
                format!("failed to set {} permissions: {error}", temporary.display())
            })?;
            fs::rename(&temporary, &destination_path).map_err(|error| {
                format!("failed to install {}: {error}", destination_path.display())
            })?;
        } else {
            return Err(format!("refusing special file: {}", source_path.display()));
        }
    }

    for entry in fs::read_dir(destination)
        .map_err(|error| format!("failed to read {}: {error}", destination.display()))?
    {
        let entry = entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
        if excluded.is_some_and(|name| entry.file_name() == name) {
            continue;
        }
        if source.join(entry.file_name()).exists() {
            continue;
        }
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", path.display()))?;
        if file_type.is_symlink() {
            return Err(format!(
                "refusing symlinked destination: {}",
                path.display()
            ));
        }
        if file_type.is_dir() {
            fs::remove_dir_all(&path)
        } else if file_type.is_file() {
            fs::remove_file(&path)
        } else {
            return Err(format!("refusing special file: {}", path.display()));
        }
        .map_err(|error| format!("failed to remove {}: {error}", path.display()))?;
    }

    fs::set_permissions(
        destination,
        fs::metadata(source)
            .map_err(|error| format!("failed to read {}: {error}", source.display()))?
            .permissions(),
    )
    .map_err(|error| {
        format!(
            "failed to set {} permissions: {error}",
            destination.display()
        )
    })
}

#[cfg(unix)]
fn sync_copilot_local_layer(
    source: &Path,
    root: &Path,
    local_rules_dir: &str,
) -> Result<(), String> {
    let destination = open_local_layer(root, local_rules_dir)?;
    run_before_destination_use(&root.join(local_rules_dir));
    sync_dir_to_fd(source, &destination)?;
    validate_local_layer(root, local_rules_dir)
}

#[cfg(not(unix))]
fn sync_copilot_local_layer(
    source: &Path,
    root: &Path,
    local_rules_dir: &str,
) -> Result<(), String> {
    sync_dir(source, &root.join(local_rules_dir))
}

#[cfg(unix)]
fn open_local_layer(root: &Path, local_rules_dir: &str) -> Result<fs::File, String> {
    let mut directory: fs::File = openat(
        CWD,
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| {
        format!(
            "failed to open repository directory {}: {error}",
            root.display()
        )
    })?
    .into();
    for component in Path::new(local_rules_dir).components() {
        directory = open_or_create_directory(&directory, component.as_os_str())?;
    }
    Ok(directory)
}

#[cfg(unix)]
fn open_existing_local_layer(
    root: &Path,
    local_rules_dir: &str,
) -> Result<Option<fs::File>, String> {
    let mut directory: fs::File = openat(
        CWD,
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| {
        format!(
            "failed to open repository directory {}: {error}",
            root.display()
        )
    })?
    .into();
    for component in Path::new(local_rules_dir).components() {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        directory = match openat(&directory, component.as_os_str(), flags, Mode::empty()) {
            Ok(next) => next.into(),
            Err(error) if error == rustix::io::Errno::NOENT => return Ok(None),
            Err(error) => return Err(format!("failed to open local rules directory: {error}")),
        };
    }
    Ok(Some(directory))
}

#[cfg(unix)]
fn copy_open_local_dir(source: &fs::File, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("failed to stage rules/local: {error}"))?;
    let mut entries =
        Dir::read_from(source).map_err(|error| format!("failed to read local rules: {error}"))?;
    while let Some(entry) = entries.read() {
        let entry = entry.map_err(|error| format!("failed to read local rules entry: {error}"))?;
        let name = entry.file_name();
        if name.to_bytes() == b"." || name.to_bytes() == b".." {
            continue;
        }
        let name = <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(name.to_bytes());
        run_before_source_entry_use(&destination.join(name));
        let directory_flags =
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        match openat(source, name, directory_flags, Mode::empty()) {
            Ok(child) => copy_open_local_dir(&fs::File::from(child), &destination.join(name))?,
            Err(_) => {
                let source_file: fs::File = openat(
                    source,
                    name,
                    OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|error| format!("failed to open local rules entry: {error}"))?
                .into();
                if !source_file
                    .metadata()
                    .map_err(|error| format!("failed to inspect local rules entry: {error}"))?
                    .is_file()
                {
                    return Err("refusing non-regular local rules entry".into());
                }
                let mut output = fs::File::create(destination.join(name))
                    .map_err(|error| format!("failed to stage local rules entry: {error}"))?;
                std::io::copy(&mut &source_file, &mut output)
                    .map_err(|error| format!("failed to copy local rules entry: {error}"))?;
                output
                    .set_permissions(source_file.metadata().unwrap().permissions())
                    .map_err(|error| format!("failed to set local rules permissions: {error}"))?;
            }
        }
    }
    Ok(())
}

#[cfg(unix)]
fn open_or_create_directory(parent: &fs::File, name: &OsStr) -> Result<fs::File, String> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    match openat(parent, name, flags, Mode::empty()) {
        Ok(directory) => Ok(directory.into()),
        Err(_) => {
            mkdirat(parent, name, Mode::RUSR | Mode::WUSR | Mode::XUSR).map_err(|error| {
                format!(
                    "failed to create directory {}: {error}",
                    name.to_string_lossy()
                )
            })?;
            openat(parent, name, flags, Mode::empty())
                .map(fs::File::from)
                .map_err(|error| {
                    format!(
                        "failed to open directory {}: {error}",
                        name.to_string_lossy()
                    )
                })
        }
    }
}

#[cfg(unix)]
fn sync_dir_to_fd(source: &Path, destination: &fs::File) -> Result<(), String> {
    for entry in fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?
    {
        let entry = entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
        let source_path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", source_path.display()))?;
        if file_type.is_symlink() || !(file_type.is_dir() || file_type.is_file()) {
            return Err(format!(
                "refusing non-regular local rules entry: {}",
                source_path.display()
            ));
        }
        if file_type.is_dir() {
            let child = open_or_create_directory(destination, &entry.file_name())?;
            sync_dir_to_fd(&source_path, &child)?;
        } else {
            let mut source_file = fs::File::open(&source_path)
                .map_err(|error| format!("failed to open {}: {error}", source_path.display()))?;
            let mut destination_file: fs::File = openat(
                destination,
                entry.file_name(),
                OFlags::WRONLY
                    | OFlags::CREATE
                    | OFlags::TRUNC
                    | OFlags::NOFOLLOW
                    | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(|error| {
                format!(
                    "failed to open local rules entry {}: {error}",
                    source_path.display()
                )
            })?
            .into();
            std::io::copy(&mut source_file, &mut destination_file)
                .map_err(|error| format!("failed to copy {}: {error}", source_path.display()))?;
            destination_file
                .set_permissions(
                    source_file
                        .metadata()
                        .map_err(|error| {
                            format!("failed to read {}: {error}", source_path.display())
                        })?
                        .permissions(),
                )
                .map_err(|error| format!("failed to set local rules permissions: {error}"))?;
        }
    }
    prune_open_local_dir(source, destination)?;
    destination
        .set_permissions(
            fs::metadata(source)
                .map_err(|error| format!("failed to read {}: {error}", source.display()))?
                .permissions(),
        )
        .map_err(|error| format!("failed to set local rules permissions: {error}"))
}

#[cfg(unix)]
fn prune_open_local_dir(source: &Path, destination: &fs::File) -> Result<(), String> {
    let mut entries = Dir::read_from(destination).map_err(|error| error.to_string())?;
    while let Some(entry) = entries.read() {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name();
        if name.to_bytes() == b"." || name.to_bytes() == b".." {
            continue;
        }
        let name = <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(name.to_bytes());
        if source.join(name).exists() {
            continue;
        }
        match openat(
            destination,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        ) {
            Ok(child) => {
                prune_open_local_dir(&source.join(name), &fs::File::from(child))?;
                unlinkat(destination, name, AtFlags::REMOVEDIR)
                    .map_err(|error| error.to_string())?;
            }
            Err(_) => {
                unlinkat(destination, name, AtFlags::empty()).map_err(|error| error.to_string())?
            }
        }
    }
    Ok(())
}

#[cfg(test)]
type PathHook = Box<dyn FnMut(&Path)>;

#[cfg(test)]
thread_local! {
    static BEFORE_DESTINATION_USE: std::cell::RefCell<Option<PathHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
thread_local! {
    static BEFORE_SOURCE_ENTRY_USE: std::cell::RefCell<Option<PathHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn run_before_destination_use(destination: &Path) {
    BEFORE_DESTINATION_USE.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(destination);
        }
    });
}

#[cfg(test)]
fn run_before_source_entry_use(source: &Path) {
    BEFORE_SOURCE_ENTRY_USE.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(source);
        }
    });
}

#[cfg(not(test))]
fn run_before_destination_use(_: &Path) {}

#[cfg(not(test))]
fn run_before_source_entry_use(_: &Path) {}

fn copy_dir(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("failed to create {}: {error}", destination.display()))?;
    let entries = fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
        let target = destination.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", entry.path().display()))?;
        run_before_source_entry_use(&entry.path());
        if file_type.is_symlink() {
            return Err(format!(
                "refusing symlink in local rules layer: {}",
                entry.path().display()
            ));
        }
        if file_type.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|error| format!("failed to copy {}: {error}", target.display()))?;
        } else {
            return Err(format!(
                "refusing special file in local rules layer: {}",
                entry.path().display()
            ));
        }
    }
    Ok(())
}

fn scaffold_credentials(claude_dir: &Path) -> Result<bool, String> {
    let credentials = claude_dir.join("atlas/credentials");
    let creds_file = credentials.join("creds.json");
    if creds_file.exists() {
        return Ok(false);
    }
    fs::create_dir_all(&credentials)
        .map_err(|error| format!("failed to create atlas/credentials: {error}"))?;
    fs::write(&creds_file, "{}\n")
        .map_err(|error| format!("failed to scaffold creds.json: {error}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&credentials, fs::Permissions::from_mode(0o700))
            .map_err(|error| format!("failed to set credentials dir mode: {error}"))?;
        fs::set_permissions(&creds_file, fs::Permissions::from_mode(0o600))
            .map_err(|error| format!("failed to set creds.json mode: {error}"))?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{
        install_agent, Agent, LocalLayer, BEFORE_DESTINATION_USE, BEFORE_SOURCE_ENTRY_USE,
    };
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn from_name_round_trips_every_agent() {
        for agent in super::ALL {
            assert_eq!(Agent::from_name(agent.name()), Some(agent));
        }
        assert_eq!(Agent::from_name("vim"), None);
    }

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-swap-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    fn write(path: &Path, contents: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }

    fn claude_stage(fixture: &Path) -> PathBuf {
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");
        write(&stage.join("agents/bar.md"), "new agent");
        stage
    }

    #[test]
    fn claude_swap_writes_rules_only_and_preserves_local_rules() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".claude/rules/old.md"), "old rule");
        write(
            &root.join(".claude/rules/local/mine.md"),
            "precious local rule",
        );
        let stage = claude_stage(&fixture);

        let report = install_agent(Agent::Claude, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/general.md")).unwrap(),
            "new rule"
        );
        assert!(!root.join(".claude/skills").exists());
        assert!(!root.join(".claude/agents").exists());
        assert!(!root.join(".claude/rules/old.md").exists());
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/local/mine.md")).unwrap(),
            "precious local rule"
        );
        assert_eq!(report.local_layer, LocalLayer::Preserved);
        let second = install_agent(Agent::Claude, &stage, &root).unwrap();
        assert_eq!(second.local_layer, LocalLayer::Preserved);
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/local/mine.md")).unwrap(),
            "precious local rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn claude_swap_never_touches_the_atlas() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".agents/atlas/vision.md"), "the vision");
        write(
            &root.join(".agents/atlas/credentials/creds.json"),
            "{\"secret\":\"keepme\"}",
        );
        let stage = claude_stage(&fixture);

        let report = install_agent(Agent::Claude, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/vision.md")).unwrap(),
            "the vision"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/creds.json")).unwrap(),
            "{\"secret\":\"keepme\"}"
        );
        assert!(!report.scaffolded_creds);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn claude_swap_scaffolds_creds_when_absent() {
        use std::os::unix::fs::PermissionsExt;
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let stage = claude_stage(&fixture);

        let report = install_agent(Agent::Claude, &stage, &root).unwrap();

        let creds = root.join(".agents/atlas/credentials/creds.json");
        assert_eq!(std::fs::read_to_string(&creds).unwrap(), "{}\n");
        assert!(report.scaffolded_creds);
        let dir_mode = std::fs::metadata(creds.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        let file_mode = std::fs::metadata(&creds).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    fn codex_stage(fixture: &Path) -> PathBuf {
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");
        stage
    }

    #[test]
    fn shared_home_moves_populated_legacy_credentials_instead_of_scaffolding() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(
            &root.join(".claude/atlas/credentials/creds.json"),
            "{\"token\":\"keep\"}\n",
        );
        write(&root.join(".claude/atlas/credentials/other-token"), "x");
        let stage = codex_stage(&fixture);

        let report = install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/creds.json")).unwrap(),
            "{\"token\":\"keep\"}\n"
        );
        assert!(root.join(".agents/atlas/credentials/other-token").exists());
        assert!(!root.join(".claude/atlas/credentials").exists());
        assert!(!report.scaffolded_creds);
        assert!(report
            .warnings
            .iter()
            .any(|w| w == "credentials moved from .claude/atlas/credentials"));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn shared_home_keeps_existing_credentials_when_moving_legacy_credentials() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(
            &root.join(".claude/atlas/credentials/creds.json"),
            "{\"token\":\"legacy\"}\n",
        );
        write(
            &root.join(".agents/atlas/credentials/other-token"),
            "current",
        );
        let stage = codex_stage(&fixture);

        let report = install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/creds.json")).unwrap(),
            "{\"token\":\"legacy\"}\n"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/other-token")).unwrap(),
            "current"
        );
        assert!(!root.join(".claude/atlas/credentials").exists());
        assert!(!report.scaffolded_creds);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn shared_home_retries_remaining_legacy_credentials_after_partial_migration() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(
            &root.join(".agents/atlas/credentials/creds.json"),
            "{\"token\":\"current\"}\n",
        );
        write(
            &root.join(".claude/atlas/credentials/other-token"),
            "legacy",
        );
        let stage = codex_stage(&fixture);

        let report = install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/creds.json")).unwrap(),
            "{\"token\":\"current\"}\n"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/other-token")).unwrap(),
            "legacy"
        );
        assert!(!root.join(".claude/atlas/credentials").exists());
        assert!(!report.scaffolded_creds);
        assert!(report
            .warnings
            .iter()
            .any(|w| w == "credentials moved from .claude/atlas/credentials"));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn shared_home_refuses_to_overwrite_existing_credential_during_migration() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(
            &root.join(".claude/atlas/credentials/creds.json"),
            "{\"token\":\"legacy\"}\n",
        );
        write(
            &root.join(".claude/atlas/credentials/other-token"),
            "legacy",
        );
        write(
            &root.join(".agents/atlas/credentials/other-token"),
            "current",
        );
        let stage = codex_stage(&fixture);

        let error = match install_agent(Agent::Codex, &stage, &root) {
            Ok(_) => panic!("credential collision should fail migration"),
            Err(error) => error,
        };

        assert!(error.contains("refusing to overwrite credential during migration"));
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/atlas/credentials/other-token")).unwrap(),
            "legacy"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/atlas/credentials/other-token")).unwrap(),
            "current"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn routed_install_warns_when_only_the_legacy_claude_layer_exists() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".claude/rules/local/pm.md"), "Use bun.");
        write(&root.join(".claude/atlas/vision.md"), "vision");
        let stage = codex_stage(&fixture);

        let report = install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".claude/rules/local/pm.md")).unwrap(),
            "Use bun."
        );
        assert!(report
            .warnings
            .contains(&"legacy .claude/rules/local preserved; run /atlas-migrate".to_string()));
        assert!(report
            .warnings
            .contains(&"legacy .claude/atlas present; run /atlas-migrate".to_string()));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn claude_install_reports_the_legacy_layer_once() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".claude/rules/local/pm.md"), "Use bun.");
        let stage = claude_stage(&fixture);

        let report = install_agent(Agent::Claude, &stage, &root).unwrap();

        let legacy: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.contains("rules/local"))
            .collect();
        assert_eq!(
            legacy,
            vec!["legacy .claude/rules/local preserved; run /atlas-migrate"]
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn opencode_config_is_never_replaced_when_it_holds_the_users_settings() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(
            &root.join(".opencode/opencode.json"),
            "{\"model\":\"mine\"}\n",
        );
        let stage = codex_stage(&fixture);
        write(
            &stage.join("config/opencode.json"),
            "{\"instructions\":[]}\n",
        );

        let report = install_agent(Agent::Opencode, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".opencode/opencode.json")).unwrap(),
            "{\"model\":\"mine\"}\n"
        );
        assert!(!report
            .destinations
            .contains(&".opencode/opencode.json".to_string()));
        assert!(report
            .warnings
            .iter()
            .any(|w| w.starts_with(".opencode/opencode.json exists")));

        // an unchanged shipped file is not a conflict
        std::fs::write(
            root.join(".opencode/opencode.json"),
            "{\"instructions\":[]}\n",
        )
        .unwrap();
        let report = install_agent(Agent::Opencode, &stage, &root).unwrap();
        assert!(report
            .destinations
            .contains(&".opencode/opencode.json".to_string()));
        assert!(report.warnings.is_empty());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn codex_swap_lands_router_and_rules() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".agents/rules/local/mine.md"), "precious");
        write(&root.join(".codex/rules/exec.rules"), "allow");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");
        write(&stage.join("agents/bar.toml"), "toml agent");

        install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            "router"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".codex/rules/general.md")).unwrap(),
            "new rule"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/rules/local/mine.md")).unwrap(),
            "precious"
        );
        assert!(!root.join(".agents/skills").exists());
        assert!(!root.join(".codex/skills").exists());
        assert!(!root.join(".codex/agents").exists());
        assert_eq!(
            std::fs::read_to_string(root.join(".codex/rules/exec.rules")).unwrap(),
            "allow"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn codex_swap_recreates_only_directories_holding_user_rules_files() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(root.join(".codex/rules/empty")).unwrap();
        write(&root.join(".codex/rules/golang/style.md"), "old rule");
        write(&root.join(".codex/rules/nested/deep/exec.rules"), "allow");
        let stage = codex_stage(&fixture);

        install_agent(Agent::Codex, &stage, &root).unwrap();

        assert!(!root.join(".codex/rules/empty").exists());
        assert!(!root.join(".codex/rules/golang").exists());
        assert_eq!(
            std::fs::read_to_string(root.join(".codex/rules/nested/deep/exec.rules")).unwrap(),
            "allow"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn codex_swap_leaves_an_existing_codex_skills_dir() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".codex/skills/x/SKILL.md"), "user skill");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");

        install_agent(Agent::Codex, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".codex/skills/x/SKILL.md")).unwrap(),
            "user skill"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn opencode_swap_lands_rules_and_config() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");
        write(&stage.join("agents/bar.md"), "oc agent");
        write(&stage.join("commands/foo.md"), "command");
        write(&stage.join("config/opencode.json"), "{}");

        install_agent(Agent::Opencode, &stage, &root).unwrap();

        assert!(!root.join(".opencode/skills").exists());
        assert!(!root.join(".opencode/agents").exists());
        assert!(!root.join(".opencode/commands").exists());
        assert!(root.join(".opencode/opencode.json").exists());
        assert!(root.join(".opencode/rules/general.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn cursor_swap_writes_rules_only() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");

        install_agent(Agent::Cursor, &stage, &root).unwrap();

        assert!(root.join(".cursor/rules/general.md").exists());
        assert!(!root.join(".cursor/skills").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn copilot_swap_replaces_github_instructions() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".github/instructions/stale.md"), "stale");
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.md"), "new rule");

        install_agent(Agent::Copilot, &stage, &root).unwrap();

        assert!(root.join(".github/instructions/general.md").exists());
        assert!(!root.join(".github/instructions/stale.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn copilot_swap_leaves_destination_untouched_when_stage_has_no_rules() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".github/instructions/stale.md"), "stale");
        // stage exists but a producer regression dropped its rules/ kind
        let stage = fixture.join("stage");
        std::fs::create_dir_all(&stage).unwrap();

        let report = install_agent(Agent::Copilot, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".github/instructions/stale.md")).unwrap(),
            "stale"
        );
        assert!(report.destinations.is_empty());
        assert_eq!(report.local_layer, LocalLayer::Mirrored);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn copilot_swap_leaves_destination_untouched_when_stage_has_no_rules_and_repo_has_local_layer()
    {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".github/instructions/stale.md"), "stale");
        write(
            &root.join(".agents/rules/local/mine.md"),
            "precious local rule",
        );
        // stage exists but a producer regression dropped its rules/ kind
        let stage = fixture.join("stage");
        std::fs::create_dir_all(&stage).unwrap();

        let report = install_agent(Agent::Copilot, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join(".github/instructions/stale.md")).unwrap(),
            "stale"
        );
        assert!(report.destinations.is_empty());
        assert_eq!(report.local_layer, LocalLayer::Mirrored);
        assert_eq!(
            std::fs::read_to_string(root.join(".github/instructions/local/mine.instructions.md"))
                .unwrap(),
            "---\napplyTo: '**'\n---\nprecious local rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn every_harness_scaffolds_its_local_layer_when_absent() {
        for agent in super::ALL {
            let fixture = fixture_dir();
            let root = fixture.join("repo");
            std::fs::create_dir_all(&root).unwrap();
            let stage = fixture.join("stage");
            write(&stage.join("rules/AGENTS.md"), "router");
            write(&stage.join("rules/general.md"), "new rule");
            write(&stage.join("rules/rules/general.md"), "new rule");
            write(&stage.join("skills/foo/SKILL.md"), "new skill");
            write(&stage.join("agents/bar.md"), "agent");

            let report = install_agent(agent, &stage, &root).unwrap();

            let local = root.join(agent.local_rules_dir());
            assert!(local.is_dir(), "{}: {}", agent.name(), local.display());
            assert_eq!(
                report.local_layer,
                if matches!(agent, Agent::Claude | Agent::Cursor | Agent::Copilot) {
                    LocalLayer::Mirrored
                } else {
                    LocalLayer::Scaffolded
                },
                "{}",
                agent.name()
            );
            std::fs::remove_dir_all(fixture).unwrap();
        }
    }

    #[test]
    fn every_harness_preserves_an_existing_local_layer() {
        for agent in super::ALL {
            let fixture = fixture_dir();
            let root = fixture.join("repo");
            let local = root.join(agent.local_rules_dir());
            write(&local.join("mine.md"), "precious");
            let stage = fixture.join("stage");
            write(&stage.join("rules/AGENTS.md"), "router");
            write(&stage.join("rules/general.md"), "new rule");
            write(&stage.join("rules/rules/general.md"), "new rule");
            write(&stage.join("skills/foo/SKILL.md"), "new skill");
            write(&stage.join("agents/bar.md"), "agent");

            let report = install_agent(agent, &stage, &root).unwrap();

            assert_eq!(
                std::fs::read_to_string(local.join("mine.md")).unwrap(),
                "precious",
                "{}",
                agent.name()
            );
            assert_eq!(
                report.local_layer,
                if matches!(agent, Agent::Claude | Agent::Cursor | Agent::Copilot) {
                    LocalLayer::Mirrored
                } else {
                    LocalLayer::Preserved
                },
                "{}",
                agent.name()
            );
            std::fs::remove_dir_all(fixture).unwrap();
        }
    }

    #[test]
    fn copilot_prunes_its_managed_files_but_not_the_local_layer() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".github/instructions/stale.md"), "stale");
        write(&root.join(".agents/rules/local/mine.md"), "precious");
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.instructions.md"), "new rule");

        install_agent(Agent::Copilot, &stage, &root).unwrap();

        assert!(root
            .join(".github/instructions/general.instructions.md")
            .exists());
        assert!(!root.join(".github/instructions/stale.md").exists());
        assert_eq!(
            std::fs::read_to_string(root.join(".github/instructions/local/mine.instructions.md"))
                .unwrap(),
            "---\napplyTo: '**'\n---\nprecious"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn copilot_swap_rejects_a_symlinked_local_layer() {
        use std::os::unix::fs::{symlink, PermissionsExt};

        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let outside = fixture.join("outside");
        write(&outside.join("keep.instructions.md"), "outside rule");
        write(&outside.join("survives.instructions.md"), "outside rule");
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir_all(root.join(".github/instructions")).unwrap();
        symlink(&outside, root.join(".github/instructions/local")).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.instructions.md"), "new rule");

        let result = install_agent(Agent::Copilot, &stage, &root);

        assert!(result.is_err());
        assert_eq!(
            std::fs::read_to_string(outside.join("keep.instructions.md")).unwrap(),
            "outside rule"
        );
        assert_eq!(
            std::fs::read_to_string(outside.join("survives.instructions.md")).unwrap(),
            "outside rule"
        );
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert!(!outside.join("general.instructions.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn copilot_swap_rejects_a_symlink_inside_the_local_layer() {
        use std::os::unix::fs::{symlink, PermissionsExt};

        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let outside = fixture.join("outside");
        write(&outside.join("keep.instructions.md"), "outside rule");
        write(&outside.join("survives.instructions.md"), "outside rule");
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir_all(root.join(".agents/rules/local")).unwrap();
        symlink(&outside, root.join(".agents/rules/local/linked")).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.instructions.md"), "new rule");

        let result = install_agent(Agent::Copilot, &stage, &root);

        assert!(result.is_err());
        assert_eq!(
            std::fs::read_to_string(outside.join("keep.instructions.md")).unwrap(),
            "outside rule"
        );
        assert_eq!(
            std::fs::read_to_string(outside.join("survives.instructions.md")).unwrap(),
            "outside rule"
        );
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert!(!outside.join("general.instructions.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn copilot_swap_rejects_a_local_layer_substituted_after_preservation() {
        use std::os::unix::fs::{symlink, PermissionsExt};

        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let local = root.join(".github/instructions/local");
        let outside = fixture.join("outside");
        write(&local.join("preserved.instructions.md"), "local rule");
        write(&outside.join("keep.instructions.md"), "outside rule");
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o700)).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.instructions.md"), "new rule");

        let local_for_hook = local.clone();
        let outside_for_hook = outside.clone();
        let mut substituted = false;
        BEFORE_DESTINATION_USE.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move |destination| {
                if !substituted && destination == local_for_hook {
                    std::fs::remove_dir_all(&local_for_hook).unwrap();
                    symlink(&outside_for_hook, &local_for_hook).unwrap();
                    substituted = true;
                }
            }));
        });

        let result = install_agent(Agent::Copilot, &stage, &root);
        BEFORE_DESTINATION_USE.with(|hook| *hook.borrow_mut() = None);

        assert!(result.is_err());
        assert_eq!(
            std::fs::read_to_string(outside.join("keep.instructions.md")).unwrap(),
            "outside rule"
        );
        assert!(!outside.join("preserved.instructions.md").exists());
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o700
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn copilot_swap_rejects_a_source_entry_substituted_after_opening_the_layer() {
        use std::os::unix::fs::{symlink, PermissionsExt};

        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let local = root.join(".agents/rules/local");
        let outside = fixture.join("outside");
        write(&local.join("mine.md"), "local rule");
        write(&outside.join("secret.instructions.md"), "outside rule");
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o700)).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("rules/general.instructions.md"), "new rule");

        let source = local.join("mine.md");
        let outside_for_hook = outside.join("secret.instructions.md");
        let mut substituted = false;
        BEFORE_SOURCE_ENTRY_USE.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move |_| {
                if !substituted {
                    std::fs::remove_file(&source).unwrap();
                    symlink(&outside_for_hook, &source).unwrap();
                    substituted = true;
                }
            }));
        });

        let result = install_agent(Agent::Copilot, &stage, &root);
        BEFORE_SOURCE_ENTRY_USE.with(|hook| *hook.borrow_mut() = None);

        assert!(result.is_err());
        assert_eq!(
            std::fs::read_to_string(outside.join("secret.instructions.md")).unwrap(),
            "outside rule"
        );
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert!(!stage.join("rules/local/mine.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn copilot_swap_syncs_nested_managed_local_directories() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let stage = fixture.join("stage");
        write(
            &stage.join("rules/nested/local/new.instructions.md"),
            "new rule",
        );
        write(
            &root.join(".github/instructions/nested/local/stale.instructions.md"),
            "stale rule",
        );

        install_agent(Agent::Copilot, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(
                root.join(".github/instructions/nested/local/new.instructions.md")
            )
            .unwrap(),
            "new rule"
        );
        assert!(!root
            .join(".github/instructions/nested/local/stale.instructions.md")
            .exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn zed_swap_updates_rules_without_moving_the_stage() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".agents/rules/local/mine.md"), "precious");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/repair/SKILL.md"), "new skill");
        write(&stage.join("agents/bar.md"), "md agent");

        let report = install_agent(Agent::Zed, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            "router"
        );
        assert!(!root.join(".agents/skills").exists());
        assert!(stage.join("skills/repair/SKILL.md").exists());
        assert!(root.join(".agents/rules/general.md").exists());
        assert!(!root.join(".zed").exists());
        assert!(root.join(".agents/rules/local/mine.md").exists());
        assert!(!root.join(".agents/agents").exists());
        assert_eq!(report.destinations, ["AGENTS.md", ".agents/rules"]);
        assert!(report.warnings.is_empty());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn zed_swap_warns_when_a_higher_precedence_instruction_file_shadows_it() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        write(&root.join(".cursorrules"), "other tool");
        write(&root.join("AGENT.md"), "singular");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "new rule");

        let report = install_agent(Agent::Zed, &stage, &root).unwrap();

        assert_eq!(
            report.warnings,
            [
                "AGENTS.md shadowed by .cursorrules — Zed reads that first",
                "AGENTS.md shadowed by AGENT.md — Zed reads that first",
            ]
        );
        // still a successful install
        assert!(root.join("AGENTS.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn zed_then_other_routed_harnesses_preserve_shared_rules() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/general.md"), "zed rule");
        write(&stage.join("skills/foo/SKILL.md"), "skill");
        write(&root.join(".zed/rules/user.md"), "user rule");

        install_agent(Agent::Zed, &stage, &root).unwrap();
        for agent in [Agent::Codex, Agent::Opencode] {
            install_agent(agent, &stage, &root).unwrap();
            assert_eq!(
                std::fs::read_to_string(root.join(".agents/rules/general.md")).unwrap(),
                "zed rule"
            );
            assert_eq!(
                std::fs::read_to_string(root.join(".zed/rules/user.md")).unwrap(),
                "user rule"
            );
        }
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn zed_reinstall_refreshes_shipped_rules_and_preserves_local_rules() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "router");
        write(&stage.join("rules/rules/old.md"), "old rule");
        write(&root.join(".agents/rules/local/mine.md"), "my rule");

        install_agent(Agent::Zed, &stage, &root).unwrap();
        std::fs::remove_file(stage.join("rules/rules/old.md")).unwrap();
        write(&stage.join("rules/rules/new.md"), "new rule");
        install_agent(Agent::Zed, &stage, &root).unwrap();

        assert!(!root.join(".agents/rules/old.md").exists());
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/rules/new.md")).unwrap(),
            "new rule"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".agents/rules/local/mine.md")).unwrap(),
            "my rule"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    // Task 3 makes the three routers byte-identical in dist, so a repo running
    // two routed harnesses gets the same root AGENTS.md from either. This is
    // the installer half of that guarantee: the second install must not
    // degrade what the first wrote.
    #[test]
    fn a_second_routed_harness_leaves_the_router_intact() {
        let fixture = fixture_dir();
        let root = fixture.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let stage = fixture.join("stage");
        write(&stage.join("rules/AGENTS.md"), "shared router");
        write(&stage.join("rules/rules/general.md"), "new rule");
        write(&stage.join("skills/foo/SKILL.md"), "new skill");
        write(&stage.join("agents/bar.md"), "agent");

        install_agent(Agent::Codex, &stage, &root).unwrap();
        install_agent(Agent::Zed, &stage, &root).unwrap();

        assert_eq!(
            std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            "shared router"
        );
        assert!(!root.join(".codex/agents/bar.md").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn native_harnesses_mirror_shared_local_rules() {
        for (agent, mirror, prefix) in [
            (Agent::Claude, ".claude/rules/local/mine.md", ""),
            (
                Agent::Cursor,
                ".cursor/rules/local/mine.mdc",
                "---\nalwaysApply: true\n---\n",
            ),
            (
                Agent::Copilot,
                ".github/instructions/local/mine.instructions.md",
                "---\napplyTo: '**'\n---\n",
            ),
        ] {
            let fixture = fixture_dir();
            let root = fixture.join("repo");
            write(&root.join(".agents/rules/local/mine.md"), "my rule");
            let stage = fixture.join("stage");
            write(&stage.join("rules/general.md"), "shipped");
            install_agent(agent, &stage, &root).unwrap();
            assert_eq!(
                std::fs::read_to_string(root.join(mirror)).unwrap(),
                format!("{prefix}my rule")
            );
            write(
                &root.join(".agents/rules/local/mine.md"),
                "---\ndescription: own\n---\nmy rule",
            );
            install_agent(agent, &stage, &root).unwrap();
            assert_eq!(
                std::fs::read_to_string(root.join(mirror)).unwrap(),
                "---\ndescription: own\n---\nmy rule"
            );
            std::fs::remove_file(root.join(".agents/rules/local/mine.md")).unwrap();
            install_agent(agent, &stage, &root).unwrap();
            assert!(!root.join(mirror).exists(), "{}", agent.name());
            std::fs::remove_dir_all(fixture).unwrap();
        }
    }

    #[test]
    fn old_native_local_rules_survive_until_migration() {
        for (agent, legacy) in [
            (Agent::Cursor, ".cursor/rules/local/mine.mdc"),
            (
                Agent::Copilot,
                ".github/instructions/local/mine.instructions.md",
            ),
        ] {
            let fixture = fixture_dir();
            let root = fixture.join("repo");
            write(&root.join(legacy), "legacy");
            write(&root.join(".agents/rules/local/shared.md"), "shared");
            let stage = fixture.join("stage");
            write(&stage.join("rules/general.md"), "shipped");
            for _ in 0..2 {
                let report = install_agent(agent, &stage, &root).unwrap();
                assert_eq!(report.local_layer, LocalLayer::Preserved);
                assert_eq!(
                    std::fs::read_to_string(root.join(legacy)).unwrap(),
                    "legacy"
                );
                assert!(report
                    .warnings
                    .iter()
                    .any(|warning| warning.contains("/atlas-migrate")));
            }
            std::fs::remove_dir_all(fixture).unwrap();
        }
    }

    #[test]
    fn routed_harnesses_preserve_shared_rules_until_zed_refreshes_them() {
        for agent in [Agent::Codex, Agent::Opencode, Agent::Zed] {
            let fixture = fixture_dir();
            let root = fixture.join("repo");
            write(&root.join(".agents/rules/old.md"), "obsolete");
            let stage = fixture.join("stage");
            write(&stage.join("rules/AGENTS.md"), "router");
            write(&stage.join("rules/rules/general.md"), "shipped");
            install_agent(agent, &stage, &root).unwrap();
            assert_eq!(
                root.join(".agents/rules/old.md").exists(),
                agent != Agent::Zed
            );
            assert!(root.join(".agents/rules/local").is_dir());
            assert!(root.join(agent.rules_dir()).join("general.md").is_file());
            assert_eq!(
                root.join(agent.rules_dir()).join("local").exists(),
                agent == Agent::Zed
            );
            std::fs::remove_dir_all(fixture).unwrap();
        }
    }
}
