use crate::atomic::write_atomically;
use crate::ecosystem::Ecosystem;
use crate::swap::Agent;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const FILE_NAME: &str = ".atlas.config.json";
pub const REPO_DIR: &str = ".agents/atlas";

pub trait Config: Serialize + DeserializeOwned {
    // printed in errors in place of the absolute directory
    const DIR: &'static str;

    fn validate(&self) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasConfig {
    pub release: String,
    pub harnesses: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystems: Option<Vec<String>>,
    pub installed: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepoConfig {
    pub release: String,
    pub harnesses: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystems: Option<Vec<String>>,
}

pub fn load<T: Config>(dir: &Path) -> Result<Option<T>, String> {
    let contents = match std::fs::read_to_string(dir.join(FILE_NAME)) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to read {}/{FILE_NAME}: {error}", T::DIR)),
    };
    let config: T = serde_json::from_str(&contents).map_err(|error| {
        format!(
            "failed to parse {}/{FILE_NAME}: {}",
            T::DIR,
            escape_control_characters(&error.to_string())
        )
    })?;
    config.validate()?;
    Ok(Some(config))
}

// parse errors echo key names from the file, which may carry terminal escapes
fn escape_control_characters(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                character.escape_default().to_string()
            } else {
                character.to_string()
            }
        })
        .collect()
}

pub fn save<T: Config>(dir: &Path, config: &T) -> Result<(), String> {
    let json = to_json(config)?;
    write_atomically(&dir.join(FILE_NAME), &json, |_| Ok(()))
        .map_err(|error| scrub_directory(&error, dir, T::DIR))
}

fn scrub_directory(error: &str, dir: &Path, replacement: &str) -> String {
    // components() drops a trailing slash that would swallow the separator after the replacement
    let dir_text = dir.components().as_path().display().to_string();
    if dir_text == "/" {
        // replacing "/" would rewrite every slash in the message, so only the leading one is swapped
        error.replace(
            &format!("/{FILE_NAME}"),
            &format!("{replacement}/{FILE_NAME}"),
        )
    } else {
        error.replace(&dir_text, replacement)
    }
}

pub fn to_json<T: Config>(config: &T) -> Result<String, String> {
    let mut json = serde_json::to_string_pretty(config)
        .map_err(|error| format!("failed to serialize {}/{FILE_NAME}: {error}", T::DIR))?;
    json.push('\n');
    Ok(json)
}

pub fn valid_entry_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && name != "." && name != ".."
}

impl Config for AtlasConfig {
    const DIR: &'static str = "~";

    fn validate(&self) -> Result<(), String> {
        for (directory, names) in &self.installed {
            let Some(relative) = directory.strip_prefix("~/") else {
                return Err(format!(
                    "invalid {}/{FILE_NAME}: directory {directory:?} must start with ~/",
                    Self::DIR
                ));
            };
            if !relative.split('/').all(valid_entry_name) {
                return Err(format!(
                    "invalid {}/{FILE_NAME}: directory {directory:?} must not contain empty, . or .. segments",
                    Self::DIR
                ));
            }
            if let Some(name) = names.iter().find(|name| !valid_entry_name(name)) {
                return Err(format!(
                    "invalid {}/{FILE_NAME}: unsafe entry name {name:?} under {directory}",
                    Self::DIR
                ));
            }
        }
        if let Some(name) = self
            .ecosystems
            .iter()
            .flatten()
            .find(|name| Ecosystem::from_name(name).is_none())
        {
            return Err(format!(
                "invalid {}/{FILE_NAME}: unknown ecosystem {name:?}",
                Self::DIR
            ));
        }
        Ok(())
    }
}

impl Config for RepoConfig {
    const DIR: &'static str = "./.agents/atlas";

    fn validate(&self) -> Result<(), String> {
        if self.harnesses.is_empty() {
            return Err(format!("invalid {}/{FILE_NAME}: no harnesses", Self::DIR));
        }
        if self.release.chars().any(char::is_control) {
            return Err(format!(
                "invalid {}/{FILE_NAME}: release contains control characters",
                Self::DIR
            ));
        }
        if let Some(name) = self
            .harnesses
            .iter()
            .find(|name| Agent::from_name(name).is_none())
        {
            return Err(format!(
                "invalid {}/{FILE_NAME}: unknown harness {name:?}",
                Self::DIR
            ));
        }
        if let Some(name) = self
            .ecosystems
            .iter()
            .flatten()
            .find(|name| Ecosystem::from_name(name).is_none())
        {
            return Err(format!(
                "invalid {}/{FILE_NAME}: unknown ecosystem {name:?}",
                Self::DIR
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{load, save, scrub_directory, to_json, AtlasConfig, RepoConfig, FILE_NAME};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    const SAMPLE: &str = include_str!("../tests/testdata/contracts/atlas-config.json");
    const REPO_SAMPLE: &str = include_str!("../tests/testdata/contracts/repo-config.json");
    const REPO_SAMPLE_PRE_ECOSYSTEMS: &str =
        include_str!("../tests/testdata/contracts/repo-config-pre-ecosystems.json");

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-config-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    fn config_with(key: &str, names: &[&str]) -> AtlasConfig {
        AtlasConfig {
            release: "atlas-1".into(),
            harnesses: vec![],
            ecosystems: None,
            installed: BTreeMap::from([(
                key.to_string(),
                names.iter().map(|name| name.to_string()).collect(),
            )]),
        }
    }

    #[test]
    fn sample_round_trips() {
        let config: AtlasConfig = serde_json::from_str(SAMPLE).unwrap();

        assert_eq!(to_json(&config).unwrap(), SAMPLE);
    }

    #[test]
    fn load_is_none_without_a_file() {
        let home = fixture_dir();

        assert_eq!(load::<AtlasConfig>(&home).unwrap(), None);
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn save_then_load() {
        let home = fixture_dir();
        let config: AtlasConfig = serde_json::from_str(SAMPLE).unwrap();

        save(&home, &config).unwrap();

        assert_eq!(load::<AtlasConfig>(&home).unwrap(), Some(config.clone()));
        assert_eq!(
            std::fs::read_to_string(home.join(FILE_NAME)).unwrap(),
            to_json(&config).unwrap()
        );
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn load_rejects_unsafe_names() {
        let cases = [
            config_with("~/.claude/skills", &["../x"]),
            config_with("/abs", &["a"]),
            config_with("~/.claude/skills", &["."]),
            config_with("~/.claude/skills", &[""]),
            config_with("~/.claude/skills", &["a/b"]),
            config_with("~/.claude/skills", &[".."]),
        ];
        for config in cases {
            let home = fixture_dir();
            std::fs::write(home.join(FILE_NAME), to_json(&config).unwrap()).unwrap();

            let error = load::<AtlasConfig>(&home).unwrap_err();

            assert!(error.starts_with("invalid ~/.atlas.config.json"), "{error}");
            std::fs::remove_dir_all(home).unwrap();
        }
    }

    #[test]
    fn load_rejects_keys_that_escape_home() {
        for key in ["~/", "~/..", "~/../../etc", "~//x", "~/./x", "~/a/../b"] {
            let home = fixture_dir();
            let config = config_with(key, &["a"]);
            std::fs::write(home.join(FILE_NAME), to_json(&config).unwrap()).unwrap();

            let error = load::<AtlasConfig>(&home).unwrap_err();

            assert!(
                error.starts_with("invalid ~/.atlas.config.json"),
                "{key}: {error}"
            );
            std::fs::remove_dir_all(home).unwrap();
        }
    }

    #[test]
    fn save_error_never_contains_the_home_path() {
        let home = fixture_dir();
        std::fs::create_dir(home.join(FILE_NAME)).unwrap();
        let config: AtlasConfig = serde_json::from_str(SAMPLE).unwrap();

        let error = save(&home, &config).unwrap_err();

        assert!(error.contains("~/.atlas.config.json"), "{error}");
        assert!(!error.contains(&home.display().to_string()), "{error}");
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn save_error_reads_tilde_for_a_home_with_a_trailing_slash() {
        let home = fixture_dir();
        std::fs::create_dir(home.join(FILE_NAME)).unwrap();
        let config: AtlasConfig = serde_json::from_str(SAMPLE).unwrap();
        let mut slashed = home.clone().into_os_string();
        slashed.push("/");

        let error = save(Path::new(&slashed), &config).unwrap_err();

        assert!(error.contains("~/.atlas.config.json"), "{error}");
        assert!(!error.contains(&home.display().to_string()), "{error}");
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn scrub_directory_leaves_other_slashes_alone_for_the_root() {
        let error = "/.atlas.config.json must be a regular file, not a symlink or special file";

        assert_eq!(
            scrub_directory(error, Path::new("/"), "~"),
            "~/.atlas.config.json must be a regular file, not a symlink or special file"
        );
    }

    #[test]
    fn load_rejects_unknown_fields() {
        let home = fixture_dir();
        std::fs::write(
            home.join(FILE_NAME),
            r#"{"release":"x","harnesses":[],"installed":{},"extra":1}"#,
        )
        .unwrap();

        let error = load::<AtlasConfig>(&home).unwrap_err();

        assert!(error.contains("~/.atlas.config.json"), "{error}");
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn repo_sample_round_trips() {
        let config: RepoConfig = serde_json::from_str(REPO_SAMPLE).unwrap();

        assert_eq!(to_json(&config).unwrap(), REPO_SAMPLE);
    }

    #[test]
    fn repo_pre_ecosystems_sample_loads_as_none() {
        let config: RepoConfig = serde_json::from_str(REPO_SAMPLE_PRE_ECOSYSTEMS).unwrap();

        assert_eq!(config.ecosystems, None);
        assert_eq!(to_json(&config).unwrap(), REPO_SAMPLE_PRE_ECOSYSTEMS);
    }

    #[test]
    fn repo_load_rejects_unknown_ecosystems() {
        let dir = fixture_dir();
        std::fs::write(
            dir.join(FILE_NAME),
            r#"{"release":"x","harnesses":["claude"],"ecosystems":["python"]}"#,
        )
        .unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert_eq!(
            error,
            "invalid ./.agents/atlas/.atlas.config.json: unknown ecosystem \"python\""
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn load_rejects_unknown_ecosystems() {
        let home = fixture_dir();
        std::fs::write(
            home.join(FILE_NAME),
            r#"{"release":"x","harnesses":[],"ecosystems":["python"],"installed":{}}"#,
        )
        .unwrap();

        let error = load::<AtlasConfig>(&home).unwrap_err();

        assert!(
            error.starts_with("invalid ~/.atlas.config.json: unknown ecosystem \"python\""),
            "{error}"
        );
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn repo_save_then_load() {
        let dir = fixture_dir();
        let config: RepoConfig = serde_json::from_str(REPO_SAMPLE).unwrap();

        save(&dir, &config).unwrap();

        assert_eq!(load::<RepoConfig>(&dir).unwrap(), Some(config));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_load_rejects_unknown_fields() {
        let dir = fixture_dir();
        std::fs::write(
            dir.join(FILE_NAME),
            r#"{"release":"x","harnesses":[],"installed":{}}"#,
        )
        .unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert!(
            error.starts_with("failed to parse ./.agents/atlas/.atlas.config.json"),
            "{error}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_load_rejects_unknown_harnesses() {
        let dir = fixture_dir();
        std::fs::write(
            dir.join(FILE_NAME),
            r#"{"release":"x","harnesses":["claude","vim"]}"#,
        )
        .unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert_eq!(
            error,
            r#"invalid ./.agents/atlas/.atlas.config.json: unknown harness "vim""#
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_load_rejects_an_empty_harness_list() {
        let dir = fixture_dir();
        std::fs::write(dir.join(FILE_NAME), r#"{"release":"x","harnesses":[]}"#).unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert_eq!(
            error,
            "invalid ./.agents/atlas/.atlas.config.json: no harnesses"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_load_error_reads_dot_not_the_absolute_path() {
        let dir = fixture_dir();
        std::fs::create_dir(dir.join(FILE_NAME)).unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert!(
            error.starts_with("failed to read ./.agents/atlas/.atlas.config.json"),
            "{error}"
        );
        assert!(!error.contains(&dir.display().to_string()), "{error}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_save_error_reads_dot_not_the_absolute_path() {
        let dir = fixture_dir();
        std::fs::create_dir(dir.join(FILE_NAME)).unwrap();
        let config: RepoConfig = serde_json::from_str(REPO_SAMPLE).unwrap();

        let error = save(&dir, &config).unwrap_err();

        assert!(
            error.contains("./.agents/atlas/.atlas.config.json"),
            "{error}"
        );
        assert!(!error.contains(&dir.display().to_string()), "{error}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn repo_load_rejects_a_release_with_control_characters() {
        let dir = fixture_dir();
        std::fs::write(
            dir.join(FILE_NAME),
            r#"{"release":"v1\u001b[2K","harnesses":["claude"]}"#,
        )
        .unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert_eq!(
            error,
            "invalid ./.agents/atlas/.atlas.config.json: release contains control characters"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn load_escapes_control_characters_in_parse_errors() {
        let dir = fixture_dir();
        std::fs::write(
            dir.join(FILE_NAME),
            r#"{"release":"x","harnesses":["claude"],"\u001b[2Kevil":1}"#,
        )
        .unwrap();

        let error = load::<RepoConfig>(&dir).unwrap_err();

        assert!(
            error.starts_with("failed to parse ./.agents/atlas/.atlas.config.json"),
            "{error}"
        );
        assert!(!error.contains('\u{1b}'), "{error:?}");
        assert!(error.contains("\\u{1b}"), "{error:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
