use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ecosystem {
    Typescript,
    React,
    Go,
    Rust,
    Db,
}

// the fixed key order: every list the CLI writes follows it
pub(crate) const ALL: [Ecosystem; 5] = [
    Ecosystem::Typescript,
    Ecosystem::React,
    Ecosystem::Go,
    Ecosystem::Rust,
    Ecosystem::Db,
];

impl Ecosystem {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Ecosystem::Typescript => "typescript",
            Ecosystem::React => "react",
            Ecosystem::Go => "go",
            Ecosystem::Rust => "rust",
            Ecosystem::Db => "db",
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
}

impl Members {
    fn paths(&self, ecosystem: Ecosystem) -> &[String] {
        match ecosystem {
            Ecosystem::Typescript => &self.typescript,
            Ecosystem::React => &self.react,
            Ecosystem::Go => &self.go,
            Ecosystem::Rust => &self.rust,
            Ecosystem::Db => &self.db,
        }
    }
}

// Task 8 adds the first non-test caller
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn filter_stage(stage: &Path, selected: &[Ecosystem]) -> Result<(), String> {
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
        prune_empty_parents(stage, path);
    }
    if let Some(router) = router {
        std::fs::write(stage.join(ROUTER), router)
            .map_err(|error| format!("failed to write {ROUTER}: {error}"))?;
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
fn prune_empty_parents(stage: &Path, removed: &Path) {
    let mut directory: Option<PathBuf> = removed.parent().map(Path::to_path_buf);
    while let Some(current) = directory {
        if current == stage || !current.starts_with(stage) {
            break;
        }
        match std::fs::remove_dir(&current) {
            Ok(()) => directory = current.parent().map(Path::to_path_buf),
            Err(_) => break,
        }
    }
}

// Task 8 adds the first non-test caller
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn names(ecosystems: &[Ecosystem]) -> Vec<String> {
    ecosystems
        .iter()
        .map(|ecosystem| ecosystem.name().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{filter_stage, names, Ecosystem, ALL};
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
        assert!(!router.contains("atlas:ecosystem="));
        assert!(router.contains("`<rules>/general-behavior.md`"));
        assert!(router.contains("`<rules>/frontend/colors.md`"));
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
    }

    #[test]
    fn keeps_selected_router_lines() {
        let dir = fixture_dir();
        stage_from_samples(&dir);

        filter_stage(&dir, &[Ecosystem::Go]).unwrap();

        let router = std::fs::read_to_string(dir.join("rules/AGENTS.md")).unwrap();
        assert!(router.contains("`<rules>/golang/style.md` <!-- atlas:ecosystem=go -->"));
        assert!(!router.contains("atlas:ecosystem=react"));
    }

    #[test]
    fn fails_without_a_manifest() {
        let dir = fixture_dir();

        let error = filter_stage(&dir, &[]).unwrap_err();

        assert!(error.contains("ecosystems.json"), "{error}");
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
    }

    #[test]
    fn a_stage_without_a_router_is_fine() {
        let dir = fixture_dir();
        stage_from_samples(&dir);
        std::fs::remove_file(dir.join("rules/AGENTS.md")).unwrap();

        filter_stage(&dir, &[]).unwrap();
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
    }
}
