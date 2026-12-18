use crate::config::{self, AtlasConfig};
use crate::ecosystem;
use crate::home;
use crate::install;
use crate::release::{self, EcosystemFlags};
use crate::releases::{Releases, REPO};
use crate::theme;
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn run(releases: &Releases) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("failed to locate the running binary: {error}"))?;
    run_with_target(releases, &exe, home::home_dir().ok().as_deref())
}

fn run_with_target(releases: &Releases, target: &Path, home: Option<&Path>) -> Result<(), String> {
    let latest = releases.latest_tag()?;
    let installed = installed_tag();
    // a broken config must not block the binary swap that might fix it
    let global = home.map_or(Ok(None), config::load::<AtlasConfig>);
    let agents_current = global.as_ref().map_or(true, |config| {
        config
            .as_ref()
            .is_none_or(|config| config.release == latest)
    });

    if installed == latest && agents_current {
        println!(
            "{}",
            theme::success().apply_to(format!("already up to date ({latest})"))
        );
        return Ok(());
    }

    if installed != latest {
        upgrade_binary(releases, &latest, target)?;
        println!(
            "{} → {} {}",
            theme::muted().apply_to(&installed),
            theme::accent().bold().apply_to(&latest),
            theme::muted().apply_to(format!("(from {REPO})"))
        );
    }

    // with no config, install has never run and there is nothing to refresh
    let (Some(home), Some(previous)) = (home, global?) else {
        return Ok(());
    };
    if previous.release == latest {
        return Ok(());
    }
    let agents = release::agents_named(&previous.harnesses);
    if agents.is_empty() {
        return Ok(());
    }
    if installed != latest {
        println!();
    }
    let ecosystems = ecosystem::resolve(
        &EcosystemFlags::default(),
        Some(&previous.ecosystems),
        ecosystem::Prompt::WithoutRecord,
        false,
        ecosystem::prompt_ecosystems,
    )?;
    install::install_agents(releases, &agents, &ecosystems, home, Some(previous))
}

fn upgrade_binary(releases: &Releases, latest: &str, target: &Path) -> Result<(), String> {
    let asset = asset_name()?;
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or("running binary has no parent directory")?;
    let download_dir = parent.join(format!(".atlas-update-{}", std::process::id()));
    std::fs::create_dir(&download_dir)
        .map_err(|error| format!("failed to create download directory: {error}"))?;

    let result = download_verify_swap(releases, latest, asset, &download_dir, target);
    let _ = std::fs::remove_dir_all(&download_dir);
    result
}

fn download_verify_swap(
    releases: &Releases,
    tag: &str,
    asset: &str,
    download_dir: &Path,
    target: &Path,
) -> Result<(), String> {
    releases.download_release(tag, asset, download_dir)?;
    releases.download_release(tag, "checksums.txt", download_dir)?;

    let data = std::fs::read(download_dir.join(asset))
        .map_err(|error| format!("failed to read downloaded binary: {error}"))?;
    let checksums = std::fs::read_to_string(download_dir.join("checksums.txt"))
        .map_err(|error| format!("failed to read checksums.txt: {error}"))?;
    verify_checksum(&checksums, asset, &data)?;

    let staged = download_dir.join(asset);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| format!("failed to mark binary executable: {error}"))?;
    }
    std::fs::rename(&staged, target)
        .map_err(|error| format!("failed to replace the binary: {error}"))?;
    Ok(())
}

// release.yml tags each release with the Cargo version it built
fn installed_tag() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

pub fn verify_checksum(checksums: &str, asset: &str, data: &[u8]) -> Result<(), String> {
    let expected = checksums
        .lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let hex = parts.next()?;
            let name = parts.next()?;
            (name == asset).then(|| hex.to_ascii_lowercase())
        })
        .ok_or_else(|| format!("checksums.txt has no entry for {asset}"))?;

    let digest = Sha256::digest(data);
    let actual: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    if actual != expected {
        return Err(format!(
            "checksum mismatch for {asset}: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

pub fn asset_name() -> Result<&'static str, String> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Ok("atlas-aarch64-apple-darwin")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok("atlas-x86_64-unknown-linux-musl")
    } else {
        Err(
            "unsupported platform — release assets exist for macOS arm64 and Linux x86_64 only"
                .into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::verify_checksum;
    use crate::config::{self, AtlasConfig};
    use crate::releases::Releases;
    use crate::test_server::serve;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "atlas-update-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    #[test]
    fn update_swaps_the_target_after_verification() {
        let fixture = fixture_dir();
        let assets = fixture.join("assets");
        std::fs::create_dir(&assets).unwrap();
        let asset = super::asset_name().unwrap();
        std::fs::write(assets.join(asset), "abc").unwrap();
        std::fs::write(
            assets.join("checksums.txt"),
            format!("{ABC_SHA256}  {asset}\n"),
        )
        .unwrap();
        let releases = Releases::at(&serve(assets, Some("v2099.0.0")));

        let target = fixture.join("atlas");
        std::fs::write(&target, "old binary").unwrap();
        super::run_with_target(&releases, &target, None).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "abc");
        let leftovers: Vec<_> = std::fs::read_dir(&fixture)
            .unwrap()
            .filter_map(|entry| {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                name.starts_with(".atlas-update-").then_some(name)
            })
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn update_leaves_the_target_alone_when_the_latest_tag_is_this_version() {
        let fixture = fixture_dir();
        let assets = fixture.join("assets");
        std::fs::create_dir(&assets).unwrap();
        let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        let releases = Releases::at(&serve(assets, Some(&tag)));

        let target = fixture.join("atlas");
        std::fs::write(&target, "current binary").unwrap();
        super::run_with_target(&releases, &target, None).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "current binary");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    fn sha256_hex(data: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    // claude.tar.gz shipping one skill, served as the current version's release
    fn current_release_with_a_skill(fixture: &Path) -> Releases {
        current_release(
            fixture,
            &["foo"],
            include_str!("../tests/testdata/empty-ecosystems.json"),
        )
    }

    fn current_release(fixture: &Path, skills: &[&str], manifest: &str) -> Releases {
        let bundle = fixture.join("bundle");
        for skill in skills {
            std::fs::create_dir_all(bundle.join("skills").join(skill)).unwrap();
            std::fs::write(bundle.join("skills").join(skill).join("SKILL.md"), skill).unwrap();
        }
        std::fs::write(bundle.join("ecosystems.json"), manifest).unwrap();
        let assets = fixture.join("assets");
        std::fs::create_dir(&assets).unwrap();
        let status = std::process::Command::new("tar")
            .arg("-czf")
            .arg(assets.join("claude.tar.gz"))
            .arg("-C")
            .arg(&bundle)
            .arg("skills")
            .arg("ecosystems.json")
            .status()
            .unwrap();
        assert!(status.success());
        let bytes = std::fs::read(assets.join("claude.tar.gz")).unwrap();
        std::fs::write(
            assets.join("checksums.txt"),
            format!("{}  claude.tar.gz\n", sha256_hex(&bytes)),
        )
        .unwrap();
        let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        Releases::at(&serve(assets, Some(&tag)))
    }

    #[cfg(unix)]
    #[test]
    fn update_refreshes_global_agents_behind_the_latest_release() {
        let fixture = fixture_dir();
        let releases = current_release_with_a_skill(&fixture);
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        config::save(
            &home,
            &AtlasConfig {
                release: "v0.0.1".into(),
                harnesses: vec!["claude".into()],
                ecosystems: None,
                installed: BTreeMap::new(),
            },
        )
        .unwrap();

        let target = fixture.join("atlas");
        std::fs::write(&target, "current binary").unwrap();
        super::run_with_target(&releases, &target, Some(&home)).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "current binary");
        assert!(home.join(".claude/skills/foo/SKILL.md").is_file());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.release, format!("v{}", env!("CARGO_PKG_VERSION")));
        assert_eq!(saved.harnesses, ["claude"]);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn update_installs_only_the_recorded_ecosystems() {
        let fixture = fixture_dir();
        let manifest = include_str!("../tests/testdata/empty-ecosystems.json")
            .replace("\"go\": []", "\"go\": [\"skills/gopher\"]")
            .replace("\"rust\": []", "\"rust\": [\"skills/crab\"]");
        let releases = current_release(&fixture, &["gopher", "crab"], &manifest);
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();
        config::save(
            &home,
            &AtlasConfig {
                release: "v0.0.1".into(),
                harnesses: vec!["claude".into()],
                ecosystems: Some(vec!["rust".into()]),
                installed: BTreeMap::new(),
            },
        )
        .unwrap();

        let target = fixture.join("atlas");
        std::fs::write(&target, "current binary").unwrap();
        super::run_with_target(&releases, &target, Some(&home)).unwrap();

        assert!(home.join(".claude/skills/crab/SKILL.md").is_file());
        assert!(!home.join(".claude/skills/gopher").exists());
        let saved = config::load::<AtlasConfig>(&home).unwrap().unwrap();
        assert_eq!(saved.ecosystems, Some(vec!["rust".to_string()]));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn update_installs_no_global_agents_without_a_config() {
        let fixture = fixture_dir();
        let releases = current_release_with_a_skill(&fixture);
        let home = fixture.join("home");
        std::fs::create_dir(&home).unwrap();

        let target = fixture.join("atlas");
        std::fs::write(&target, "current binary").unwrap();
        super::run_with_target(&releases, &target, Some(&home)).unwrap();

        assert!(!home.join(".claude").exists());
        assert!(config::load::<AtlasConfig>(&home).unwrap().is_none());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn update_keeps_the_target_when_the_checksum_does_not_match() {
        let fixture = fixture_dir();
        let assets = fixture.join("assets");
        std::fs::create_dir(&assets).unwrap();
        let asset = super::asset_name().unwrap();
        std::fs::write(assets.join(asset), "tampered").unwrap();
        std::fs::write(
            assets.join("checksums.txt"),
            format!("{ABC_SHA256}  {asset}\n"),
        )
        .unwrap();
        let releases = Releases::at(&serve(assets, Some("v2099.0.0")));

        let target = fixture.join("atlas");
        std::fs::write(&target, "old binary").unwrap();
        let error = super::run_with_target(&releases, &target, None).unwrap_err();

        assert!(error.contains("checksum mismatch"), "{error}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "old binary");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn asset_name_is_an_atlas_binary() {
        assert!(super::asset_name().unwrap().starts_with("atlas-"));
    }

    #[test]
    fn verify_checksum_accepts_a_matching_entry() {
        let checksums = format!("{ABC_SHA256}  atlas-aarch64-apple-darwin\n");
        assert!(verify_checksum(&checksums, "atlas-aarch64-apple-darwin", b"abc").is_ok());
    }

    #[test]
    fn verify_checksum_rejects_a_mismatch() {
        let checksums = format!("{ABC_SHA256}  atlas-aarch64-apple-darwin\n");
        let error =
            verify_checksum(&checksums, "atlas-aarch64-apple-darwin", b"tampered").unwrap_err();
        assert!(error.contains("checksum mismatch"), "{error}");
    }

    #[test]
    fn verify_checksum_rejects_a_missing_entry() {
        let error = verify_checksum("", "atlas-aarch64-apple-darwin", b"abc").unwrap_err();
        assert!(error.contains("no entry"), "{error}");
    }
}
