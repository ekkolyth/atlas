use crate::gh::{Gh, REPO};
use crate::theme;
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn run(gh: &Gh) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("failed to locate the running binary: {error}"))?;
    run_with_target(gh, &exe)
}

fn run_with_target(gh: &Gh, target: &Path) -> Result<(), String> {
    gh.ensure_ready()?;

    let tags = gh.release_tags()?;
    let latest = latest_tag(&tags, "v")
        .ok_or("no v* release found on ekkolyth/atlas — cut one with the release workflow")?;

    let installed = installed_tag();
    if installed == latest {
        println!(
            "{}",
            theme::success().apply_to(format!("already up to date ({latest})"))
        );
        return Ok(());
    }

    let asset = asset_name()?;
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or("running binary has no parent directory")?;
    let download_dir = parent.join(format!(".atlas-update-{}", std::process::id()));
    std::fs::create_dir(&download_dir)
        .map_err(|error| format!("failed to create download directory: {error}"))?;

    let result = download_verify_swap(gh, latest, asset, &download_dir, target);
    let _ = std::fs::remove_dir_all(&download_dir);
    result?;

    println!(
        "{} → {} {}",
        theme::muted().apply_to(&installed),
        theme::accent().bold().apply_to(&latest),
        theme::muted().apply_to(format!("(from {REPO})"))
    );
    Ok(())
}

fn download_verify_swap(
    gh: &Gh,
    tag: &str,
    asset: &str,
    download_dir: &Path,
    target: &Path,
) -> Result<(), String> {
    gh.download_release(tag, asset, download_dir)?;
    gh.download_release(tag, "checksums.txt", download_dir)?;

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

pub fn latest_tag<'a>(tags: &'a [String], prefix: &str) -> Option<&'a str> {
    // releases list is newest-first, so the first matching tag is the latest
    tags.iter()
        .map(String::as_str)
        .find(|tag| tag.starts_with(prefix))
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
    use super::{latest_tag, verify_checksum};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-update-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    #[cfg(unix)]
    fn write_shim(dir: &std::path::Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("gh");
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    #[cfg(unix)]
    fn update_swaps_the_target_after_verification() {
        let fixture = fixture_dir();

        // fixtures the fake gh will "download"
        let fixtures = fixture.join("fixtures");
        std::fs::create_dir(&fixtures).unwrap();
        let asset = super::asset_name().unwrap();
        std::fs::write(fixtures.join(asset), "abc").unwrap();
        std::fs::write(
            fixtures.join("checksums.txt"),
            format!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  {asset}\n"),
        )
        .unwrap();

        // fake gh: answers release_tags with one v tag; copies fixtures on
        // download, and fails any download not aimed at ekkolyth/atlas
        let shim = write_shim(
            &fixture,
            r#"if [ "$1" = "api" ]; then echo "v2099.0.0"; exit 0; fi
if [ "$1" = "release" ]; then
    case "$*" in *"--repo ekkolyth/atlas"*) ;; *) exit 1 ;; esac
    dir=""; pattern=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --dir) dir="$2"; shift 2 ;;
            --pattern) pattern="$2"; shift 2 ;;
            *) shift ;;
        esac
    done
    cp "$ATLAS_TEST_FIXTURES/$pattern" "$dir/"
    exit 0
fi
exit 0"#,
        );

        let target = fixture.join("ekko");
        std::fs::write(&target, "old binary").unwrap();

        let gh = crate::gh::Gh::with_program_and_env(
            shim,
            vec![("ATLAS_TEST_FIXTURES".into(), fixtures.display().to_string())],
        );
        super::run_with_target(&gh, &target).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "abc");
        // temp download dir cleaned up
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
    #[cfg(unix)]
    fn update_leaves_the_target_alone_when_the_latest_tag_is_this_version() {
        let fixture = fixture_dir();

        // fake gh: the newest v tag is this build's own; any download fails
        let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        let shim = write_shim(
            &fixture,
            &format!(
                r#"if [ "$1" = "api" ]; then echo "{tag}"; exit 0; fi
if [ "$1" = "release" ]; then exit 1; fi
exit 0"#
            ),
        );

        let target = fixture.join("ekko");
        std::fs::write(&target, "current binary").unwrap();

        let gh = crate::gh::Gh::with_program_and_env(shim, Vec::new());
        super::run_with_target(&gh, &target).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "current binary");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn latest_tag_selects_only_its_own_prefix() {
        let tags: Vec<String> = [
            "extension-20260812-161630",
            "dvcfg-20260814-100000",
            "cli-20260813-090000",
            "extension-20260810-174824",
            "dvcfg-20260801-000000",
            "cli-20260801-000000",
        ]
        .map(String::from)
        .to_vec();

        assert_eq!(latest_tag(&tags, "cli-"), Some("cli-20260813-090000"));
        assert_eq!(latest_tag(&tags, "dvcfg-"), Some("dvcfg-20260814-100000"));
        assert_eq!(
            latest_tag(&tags, "extension-"),
            Some("extension-20260812-161630")
        );
    }

    #[test]
    fn asset_name_is_an_atlas_binary() {
        assert!(super::asset_name().unwrap().starts_with("atlas-"));
    }

    #[test]
    fn latest_tag_is_none_without_a_match() {
        let tags = vec!["extension-20260812-161630".to_string()];
        assert_eq!(latest_tag(&tags, "cli-"), None);
        assert_eq!(latest_tag(&[], "dvcfg-"), None);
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
