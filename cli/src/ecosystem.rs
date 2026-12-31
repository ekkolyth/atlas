use crate::release::EcosystemFlags;
use crate::theme;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ecosystem {
    Typescript,
    React,
    Go,
    Rust,
    Db,
    Lua,
}

// the fixed key order: every list the CLI writes follows it
pub(crate) const ALL: [Ecosystem; 6] = [
    Ecosystem::Typescript,
    Ecosystem::React,
    Ecosystem::Go,
    Ecosystem::Rust,
    Ecosystem::Db,
    Ecosystem::Lua,
];

impl Ecosystem {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Ecosystem::Typescript => "typescript",
            Ecosystem::React => "react",
            Ecosystem::Go => "go",
            Ecosystem::Rust => "rust",
            Ecosystem::Db => "db",
            Ecosystem::Lua => "lua",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Ecosystem> {
        ALL.into_iter().find(|ecosystem| ecosystem.name() == name)
    }
}

const MANIFEST: &str = "ecosystems.json";
const ROUTER: &str = "rules/AGENTS.md";
const MARKER_OPEN: &str = "<!-- atlas:ecosystem=";
const MARKER_CLOSE: &str = " -->";

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    ecosystems: Members,
}

// field names are the Ecosystem::name() keys; a test ties the two together
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Members {
    typescript: Vec<String>,
    react: Vec<String>,
    go: Vec<String>,
    rust: Vec<String>,
    db: Vec<String>,
    lua: Vec<String>,
}

impl Members {
    fn paths(&self, ecosystem: Ecosystem) -> &[String] {
        match ecosystem {
            Ecosystem::Typescript => &self.typescript,
            Ecosystem::React => &self.react,
            Ecosystem::Go => &self.go,
            Ecosystem::Rust => &self.rust,
            Ecosystem::Db => &self.db,
            Ecosystem::Lua => &self.lua,
        }
    }
}

pub(crate) fn filter_stage(stage: &Path, selected: &[Ecosystem]) -> Result<(), String> {
    refuse_symlinks(stage)?;
    let text = std::fs::read_to_string(stage.join(MANIFEST))
        .map_err(|error| format!("failed to read {MANIFEST}: {error}"))?;
    let manifest: Manifest = serde_json::from_str(&text)
        .map_err(|error| format!("failed to parse {MANIFEST}: {error}"))?;
    let mut unselected = Vec::new();
    for ecosystem in ALL {
        for path in manifest.ecosystems.paths(ecosystem) {
            let full = stage.join(safe_relative(path)?);
            std::fs::symlink_metadata(&full)
                .map_err(|_| format!("{MANIFEST} lists missing path {path:?}"))?;
            if !selected.contains(&ecosystem) {
                unselected.push(full);
            }
        }
    }
    // parsed before anything is removed, so a bad router leaves the stage untouched
    let router = filtered_router(stage, selected)?;
    for path in &unselected {
        remove(path)?;
        prune_empty_parents(stage, path)?;
    }
    if let Some(router) = router {
        std::fs::write(stage.join(ROUTER), router)
            .map_err(|error| format!("failed to write {ROUTER}: {error}"))?;
    }
    Ok(())
}

// a valid stage never holds a symlink, and removing or rewriting through one would
// reach files outside the stage
fn refuse_symlinks(directory: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(directory)
        .map_err(|error| format!("failed to read {}: {error}", directory.display()))?
    {
        let entry = entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", path.display()))?;
        if file_type.is_symlink() {
            return Err(format!("refusing symlink in stage: {}", path.display()));
        }
        if file_type.is_dir() {
            refuse_symlinks(&path)?;
        }
    }
    Ok(())
}

fn safe_relative(path: &str) -> Result<&Path, String> {
    let relative = Path::new(path);
    let is_safe = !path.is_empty()
        && relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
    if is_safe {
        Ok(relative)
    } else {
        Err(format!("{MANIFEST} lists unsafe path {path:?}"))
    }
}

fn filtered_router(stage: &Path, selected: &[Ecosystem]) -> Result<Option<String>, String> {
    let text = match std::fs::read_to_string(stage.join(ROUTER)) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to read {ROUTER}: {error}")),
    };
    let mut kept = String::new();
    for line in text.split_inclusive('\n') {
        match marker(line)? {
            Some(ecosystem) if !selected.contains(&ecosystem) => {}
            _ => kept.push_str(line),
        }
    }
    Ok(Some(kept))
}

fn marker(line: &str) -> Result<Option<Ecosystem>, String> {
    let Some(open) = line.find(MARKER_OPEN) else {
        return Ok(None);
    };
    let after_open = &line[open + MARKER_OPEN.len()..];
    let Some(close) = after_open.find(MARKER_CLOSE) else {
        return Err(format!("unterminated ecosystem marker in {ROUTER}"));
    };
    let key = &after_open[..close];
    Ecosystem::from_name(key)
        .map(Some)
        .ok_or_else(|| format!("unknown ecosystem {key:?} in {ROUTER}"))
}

// an earlier entry can already have removed this one (a file inside a listed directory)
fn remove(path: &Path) -> Result<(), String> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("failed to remove {}: {error}", path.display())),
    };
    let result = if metadata.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    result.map_err(|error| format!("failed to remove {}: {error}", path.display()))
}

// swap::sync_dir_except recreates every source directory, so an emptied one would
// otherwise survive in the user's tree
fn prune_empty_parents(stage: &Path, removed: &Path) -> Result<(), String> {
    let mut directory: Option<PathBuf> = removed.parent().map(Path::to_path_buf);
    while let Some(current) = directory {
        if current == stage || !current.starts_with(stage) {
            break;
        }
        match std::fs::remove_dir(&current) {
            Ok(()) => directory = current.parent().map(Path::to_path_buf),
            Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => break,
            Err(error) => {
                return Err(format!("failed to remove {}: {error}", current.display()));
            }
        }
    }
    Ok(())
}

pub(crate) fn names(ecosystems: &[Ecosystem]) -> Vec<String> {
    ecosystems
        .iter()
        .map(|ecosystem| ecosystem.name().to_string())
        .collect()
}

pub(crate) enum Prompt {
    Always,
    WithoutRecord,
}

// ALL order, with Typescript added when React is picked
pub(crate) fn with_implied(picked: &[Ecosystem]) -> Vec<Ecosystem> {
    ALL.into_iter()
        .filter(|ecosystem| {
            picked.contains(ecosystem)
                || (*ecosystem == Ecosystem::Typescript && picked.contains(&Ecosystem::React))
        })
        .collect()
}

// `recorded` is None without a config, Some(None) for a config from before ecosystems
// existed (which installed everything), and Some(Some(names)) otherwise
pub(crate) fn resolve(
    flags: &EcosystemFlags,
    recorded: Option<&Option<Vec<String>>>,
    prompt: Prompt,
    interactive: bool,
    pick: impl FnOnce(&[Ecosystem]) -> Result<Vec<Ecosystem>, String>,
) -> Result<Vec<Ecosystem>, String> {
    let flagged = flags.selected();
    if !flagged.is_empty() {
        return Ok(flagged);
    }
    let previous = recorded.map(|record| match record {
        Some(names) => with_implied(
            &ALL.into_iter()
                .filter(|ecosystem| names.iter().any(|name| name == ecosystem.name()))
                .collect::<Vec<_>>(),
        ),
        None => ALL.to_vec(),
    });
    let ask = interactive
        && match prompt {
            Prompt::Always => true,
            Prompt::WithoutRecord => previous.is_none(),
        };
    if ask {
        return Ok(with_implied(&pick(previous.as_deref().unwrap_or(&[]))?));
    }
    Ok(previous.unwrap_or_default())
}

// no test calls this: it needs a terminal
pub(crate) fn prompt_ecosystems(preselected: &[Ecosystem]) -> Result<Vec<Ecosystem>, String> {
    let labels: Vec<&str> = ALL.iter().map(|ecosystem| ecosystem.name()).collect();
    let defaults: Vec<bool> = ALL
        .iter()
        .map(|ecosystem| preselected.contains(ecosystem))
        .collect();
    let picked = dialoguer::MultiSelect::with_theme(&theme::Picker {
        hint: "space to toggle, enter to confirm",
    })
    .with_prompt("ecosystems to install")
    .items(&labels)
    .defaults(&defaults)
    .interact()
    .map_err(|error| format!("selection failed: {error}"))?;
    Ok(picked.into_iter().map(|index| ALL[index]).collect())
}

#[cfg(test)]
mod tests {
    use super::{filter_stage, names, resolve, Ecosystem, Prompt, ALL};
    use crate::release::EcosystemFlags;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    const MANIFEST_SAMPLE: &str = include_str!("../tests/testdata/contracts/ecosystems.json");
    const ROUTER_SAMPLE: &str = include_str!("../tests/testdata/contracts/router-agents.md");
    const GO_LINE: &str = "| `**/*.go` | `<rules>/golang/style.md` <!-- atlas:ecosystem=go --> |\n";

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-ecosystem-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    fn write(dir: &Path, relative: &str, content: &str) {
        let path = dir.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn stage_from_samples(dir: &Path) {
        write(dir, "ecosystems.json", MANIFEST_SAMPLE);
        write(dir, "rules/AGENTS.md", ROUTER_SAMPLE);
        write(dir, "rules/rules/typescript/style.md", "ts");
        write(dir, "skills/nextjs/SKILL.md", "next");
        write(dir, "commands/nextjs.md", "next");
        write(dir, "rules/rules/general.md", "general");
    }

    fn manifest_with(key: &str, paths: &str) -> String {
        MANIFEST_SAMPLE.replace(&format!("\"{key}\": []"), &format!("\"{key}\": {paths}"))
    }

    #[test]
    fn names_lists_the_keys() {
        assert_eq!(names(&[Ecosystem::Go]), ["go"]);
    }

    #[test]
    fn from_name_inverts_name_for_every_ecosystem() {
        for ecosystem in ALL {
            assert_eq!(Ecosystem::from_name(ecosystem.name()), Some(ecosystem));
        }
    }

    #[test]
    fn removes_unselected_paths_and_router_lines() {
        let dir = fixture_dir();
        stage_from_samples(&dir);

        filter_stage(&dir, &[]).unwrap();

        assert!(!dir.join("rules/rules/typescript/style.md").exists());
        assert!(!dir.join("skills/nextjs").exists());
        assert!(!dir.join("commands/nextjs.md").exists());
        assert!(dir.join("rules/rules/general.md").exists());
        let router = std::fs::read_to_string(dir.join("rules/AGENTS.md")).unwrap();
        assert!(!router.contains("atlas:ecosystem="), "{router}");
        assert!(router.contains("`<rules>/general-behavior.md`"), "{router}");
        assert!(router.contains("`<rules>/frontend/colors.md`"), "{router}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn keeps_everything_selected() {
        let dir = fixture_dir();
        stage_from_samples(&dir);

        filter_stage(&dir, &[Ecosystem::Typescript, Ecosystem::React]).unwrap();

        assert!(dir.join("rules/rules/typescript/style.md").exists());
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        assert!(dir.join("commands/nextjs.md").exists());
        let router = std::fs::read_to_string(dir.join("rules/AGENTS.md")).unwrap();
        assert_eq!(router, ROUTER_SAMPLE.replace(GO_LINE, ""));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn keeps_selected_router_lines() {
        let dir = fixture_dir();
        stage_from_samples(&dir);

        filter_stage(&dir, &[Ecosystem::Go]).unwrap();

        let router = std::fs::read_to_string(dir.join("rules/AGENTS.md")).unwrap();
        assert!(
            router.contains("`<rules>/golang/style.md` <!-- atlas:ecosystem=go -->"),
            "{router}"
        );
        assert!(!router.contains("atlas:ecosystem=react"), "{router}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_without_a_manifest() {
        let dir = fixture_dir();

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("ecosystems.json"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_an_unknown_key() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        write(
            &dir,
            "ecosystems.json",
            &MANIFEST_SAMPLE.replace("\"db\": []", "\"db\": [], \"python\": []"),
        );

        assert!(filter_stage(&dir, &[]).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_an_escaping_path_before_removing_anything() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        write(
            &dir,
            "ecosystems.json",
            &manifest_with("rust", "[\"../outside\"]"),
        );

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("unsafe path"), "{error}");
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_a_symlinked_directory_before_removing_anything() {
        let dir = fixture_dir();
        let outside = fixture_dir();
        stage_from_samples(&dir);
        write(&outside, "secret", "keep");
        std::os::unix::fs::symlink(&outside, dir.join("escape")).unwrap();
        write(
            &dir,
            "ecosystems.json",
            &manifest_with("rust", "[\"escape/secret\"]"),
        );

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("refusing symlink"), "{error}");
        assert_eq!(
            std::fs::read_to_string(outside.join("secret")).unwrap(),
            "keep"
        );
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&outside).unwrap();
    }

    #[test]
    fn fails_on_a_symlinked_router_before_rewriting_it() {
        let dir = fixture_dir();
        let outside = fixture_dir();
        stage_from_samples(&dir);
        write(&outside, "notes.md", ROUTER_SAMPLE);
        std::fs::remove_file(dir.join("rules/AGENTS.md")).unwrap();
        std::os::unix::fs::symlink(outside.join("notes.md"), dir.join("rules/AGENTS.md")).unwrap();

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("refusing symlink"), "{error}");
        assert_eq!(
            std::fs::read_to_string(outside.join("notes.md")).unwrap(),
            ROUTER_SAMPLE
        );
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&outside).unwrap();
    }

    #[test]
    fn fails_on_a_missing_path_before_removing_anything() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        write(
            &dir,
            "ecosystems.json",
            &manifest_with("go", "[\"rules/rules/golang/style.md\"]"),
        );

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("missing path"), "{error}");
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_an_unknown_router_key_before_removing_anything() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        let router = format!("{ROUTER_SAMPLE}- x <!-- atlas:ecosystem=python -->\n");
        write(&dir, "rules/AGENTS.md", &router);

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("unknown ecosystem \"python\""), "{error}");
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        assert!(dir.join("rules/rules/typescript/style.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_an_unterminated_router_marker_before_removing_anything() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        let router = format!("{ROUTER_SAMPLE}- x <!-- atlas:ecosystem=go\n");
        write(&dir, "rules/AGENTS.md", &router);

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("unterminated ecosystem marker"), "{error}");
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        assert!(dir.join("rules/rules/typescript/style.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fails_on_an_unknown_top_level_manifest_key() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        write(
            &dir,
            "ecosystems.json",
            &MANIFEST_SAMPLE.replacen("{", "{\"extra\": [],", 1),
        );

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("failed to parse ecosystems.json"), "{error}");
        assert!(dir.join("skills/nextjs/SKILL.md").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stage_without_a_router_is_fine() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        std::fs::remove_file(dir.join("rules/AGENTS.md")).unwrap();

        filter_stage(&dir, &[]).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn prunes_directories_left_empty() {
        let dir = fixture_dir();
        stage_from_samples(&dir);

        filter_stage(&dir, &[]).unwrap();

        assert!(!dir.join("rules/rules/typescript").exists());
        assert!(!dir.join("skills/nextjs").exists());
        assert!(!dir.join("commands").exists());
        assert!(dir.join("rules/rules").exists());
        assert!(dir.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn manifest_keys_match_ecosystem_names() {
        let dir = fixture_dir();
        let members: Vec<String> = ALL
            .iter()
            .map(|ecosystem| format!("\"{}\": []", ecosystem.name()))
            .collect();
        write(
            &dir,
            "ecosystems.json",
            &format!("{{\"ecosystems\":{{{}}}}}", members.join(",")),
        );

        filter_stage(&dir, &[]).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn no_pick(_: &[Ecosystem]) -> Result<Vec<Ecosystem>, String> {
        panic!("picker must not run")
    }

    fn recorded_go() -> Option<Vec<String>> {
        Some(vec!["go".into()])
    }

    #[test]
    fn flags_replace_the_record() {
        let flags = EcosystemFlags {
            rust: true,
            ..Default::default()
        };
        let record = recorded_go();
        let result = resolve(&flags, Some(&record), Prompt::Always, true, no_pick);
        assert_eq!(result, Ok(vec![Ecosystem::Rust]));
    }

    #[test]
    fn a_recorded_list_is_reused() {
        let record = recorded_go();
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::WithoutRecord,
            true,
            no_pick,
        );
        assert_eq!(result, Ok(vec![Ecosystem::Go]));
    }

    #[test]
    fn a_recorded_react_brings_typescript() {
        let record = Some(vec!["react".to_string()]);
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::WithoutRecord,
            false,
            no_pick,
        );
        assert_eq!(result, Ok(vec![Ecosystem::Typescript, Ecosystem::React]));
    }

    #[test]
    fn install_reuses_the_record_without_a_terminal() {
        let record = recorded_go();
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::Always,
            false,
            no_pick,
        );
        assert_eq!(result, Ok(vec![Ecosystem::Go]));
    }

    #[test]
    fn an_old_record_means_every_ecosystem() {
        let record = None;
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::WithoutRecord,
            false,
            no_pick,
        );
        assert_eq!(result, Ok(ALL.to_vec()));
    }

    #[test]
    fn no_record_without_a_terminal_is_core_only() {
        let result = resolve(
            &EcosystemFlags::default(),
            None,
            Prompt::Always,
            false,
            no_pick,
        );
        assert_eq!(result, Ok(vec![]));
    }

    #[test]
    fn install_prompts_with_the_record_preselected() {
        let record = recorded_go();
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::Always,
            true,
            |preselected| {
                assert_eq!(preselected, [Ecosystem::Go]);
                Ok(vec![Ecosystem::React])
            },
        );
        assert_eq!(result, Ok(vec![Ecosystem::Typescript, Ecosystem::React]));
    }

    #[test]
    fn install_preselects_everything_for_an_old_record() {
        let record = None;
        let result = resolve(
            &EcosystemFlags::default(),
            Some(&record),
            Prompt::Always,
            true,
            |preselected| {
                assert_eq!(preselected, ALL);
                Ok(vec![])
            },
        );
        assert_eq!(result, Ok(vec![]));
    }

    #[test]
    fn sync_prompts_only_without_a_record() {
        let result = resolve(
            &EcosystemFlags::default(),
            None,
            Prompt::WithoutRecord,
            true,
            |preselected| {
                assert!(preselected.is_empty());
                Ok(vec![Ecosystem::Go])
            },
        );
        assert_eq!(result, Ok(vec![Ecosystem::Go]));
    }

    #[test]
    fn picker_errors_propagate() {
        let result = resolve(
            &EcosystemFlags::default(),
            None,
            Prompt::Always,
            true,
            |_| Err("selection failed: x".to_string()),
        );
        assert_eq!(result, Err("selection failed: x".to_string()));
    }
}
