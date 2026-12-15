use crate::atomic::write_atomically;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const FILE_NAME: &str = ".atlas.config.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasConfig {
    pub release: String,
    pub harnesses: Vec<String>,
    pub installed: BTreeMap<String, Vec<String>>,
}

pub fn load(home: &Path) -> Result<Option<AtlasConfig>, String> {
    let contents = match std::fs::read_to_string(home.join(FILE_NAME)) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to read ~/{FILE_NAME}: {error}")),
    };
    let config: AtlasConfig = serde_json::from_str(&contents)
        .map_err(|error| format!("failed to parse ~/{FILE_NAME}: {error}"))?;
    validate(&config)?;
    Ok(Some(config))
}

pub fn save(home: &Path, config: &AtlasConfig) -> Result<(), String> {
    let json = to_json(config)?;
    // components() drops a trailing slash that would swallow the separator after ~
    let home_text = home.components().as_path().display().to_string();
    write_atomically(&home.join(FILE_NAME), &json, |_| Ok(()))
        .map_err(|error| error.replace(&home_text, "~"))
}

pub fn to_json(config: &AtlasConfig) -> Result<String, String> {
    let mut json = serde_json::to_string_pretty(config)
        .map_err(|error| format!("failed to serialize ~/{FILE_NAME}: {error}"))?;
    json.push('\n');
    Ok(json)
}

pub fn valid_entry_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && name != "." && name != ".."
}

fn validate(config: &AtlasConfig) -> Result<(), String> {
    for (directory, names) in &config.installed {
        let Some(relative) = directory.strip_prefix("~/") else {
            return Err(format!(
                "invalid ~/{FILE_NAME}: directory {directory:?} must start with ~/"
            ));
        };
        if !relative.split('/').all(valid_entry_name) {
            return Err(format!(
                "invalid ~/{FILE_NAME}: directory {directory:?} must not contain empty, . or .. segments"
            ));
        }
        if let Some(name) = names.iter().find(|name| !valid_entry_name(name)) {
            return Err(format!(
                "invalid ~/{FILE_NAME}: unsafe entry name {name:?} under {directory}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{load, save, to_json, AtlasConfig, FILE_NAME};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    const SAMPLE: &str = include_str!("../tests/testdata/contracts/atlas-config.json");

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

        assert_eq!(load(&home).unwrap(), None);
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn save_then_load() {
        let home = fixture_dir();
        let config: AtlasConfig = serde_json::from_str(SAMPLE).unwrap();

        save(&home, &config).unwrap();

        assert_eq!(load(&home).unwrap(), Some(config.clone()));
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

            let error = load(&home).unwrap_err();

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

            let error = load(&home).unwrap_err();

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
    fn load_rejects_unknown_fields() {
        let home = fixture_dir();
        std::fs::write(
            home.join(FILE_NAME),
            r#"{"release":"x","harnesses":[],"installed":{},"extra":1}"#,
        )
        .unwrap();

        let error = load(&home).unwrap_err();

        assert!(error.contains("~/.atlas.config.json"), "{error}");
        std::fs::remove_dir_all(home).unwrap();
    }
}
