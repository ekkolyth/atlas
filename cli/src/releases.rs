use serde::Deserialize;
use std::path::Path;

pub const REPO: &str = "ekkolyth/atlas";

// the binary-level tests point atlas at a local stand-in for GitHub
const BASE_URL_OVERRIDE: &str = "ATLAS_RELEASES_URL";

pub struct Releases {
    latest_url: String,
    download_url: String,
}

#[derive(Deserialize)]
struct LatestRelease {
    tag_name: String,
}

impl Releases {
    pub fn new() -> Self {
        match std::env::var(BASE_URL_OVERRIDE) {
            Ok(base) if !base.is_empty() => Self::at(&base),
            _ => Self::github(),
        }
    }

    fn github() -> Self {
        Self {
            latest_url: format!("https://api.github.com/repos/{REPO}/releases/latest"),
            download_url: format!("https://github.com/{REPO}/releases/download"),
        }
    }

    pub fn at(base: &str) -> Self {
        Self {
            latest_url: format!("{base}/releases/latest"),
            download_url: format!("{base}/releases/download"),
        }
    }

    pub fn latest_tag(&self) -> Result<String, String> {
        let mut response = ureq::get(&self.latest_url)
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|error| match error {
                ureq::Error::StatusCode(404) => format!("no release found on {REPO}"),
                error => format!("failed to read the latest {REPO} release: {error}"),
            })?;
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|error| format!("failed to read the latest {REPO} release: {error}"))?;
        let latest: LatestRelease = serde_json::from_str(&body)
            .map_err(|error| format!("unexpected latest-release response from {REPO}: {error}"))?;
        Ok(latest.tag_name)
    }

    pub fn download_release(&self, tag: &str, asset: &str, dir: &Path) -> Result<(), String> {
        let url = format!("{}/{tag}/{asset}", self.download_url);
        let response = ureq::get(&url)
            .call()
            .map_err(|error| format!("failed to download {asset} from {tag}: {error}"))?;
        let mut file = std::fs::File::create(dir.join(asset))
            .map_err(|error| format!("failed to write {asset}: {error}"))?;
        std::io::copy(&mut response.into_body().into_reader(), &mut file)
            .map_err(|error| format!("failed to download {asset} from {tag}: {error}"))?;
        Ok(())
    }
}

impl Default for Releases {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Releases;
    use crate::test_server::serve;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> std::path::PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "atlas-releases-test-{}-{counter}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&fixture);
        std::fs::create_dir_all(fixture.join("assets")).unwrap();
        std::fs::create_dir(fixture.join("downloads")).unwrap();
        fixture
    }

    #[test]
    fn targets_ekkolyth_atlas_on_github() {
        let releases = Releases::github();
        assert_eq!(
            releases.latest_url,
            "https://api.github.com/repos/ekkolyth/atlas/releases/latest"
        );
        assert_eq!(
            releases.download_url,
            "https://github.com/ekkolyth/atlas/releases/download"
        );
    }

    #[test]
    fn reads_the_latest_tag() {
        let fixture = fixture_dir();
        let releases = Releases::at(&serve(fixture.join("assets"), Some("v1.2.3")));
        assert_eq!(releases.latest_tag(), Ok("v1.2.3".to_string()));
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn reports_a_repo_without_releases() {
        let fixture = fixture_dir();
        let releases = Releases::at(&serve(fixture.join("assets"), None));
        let error = releases.latest_tag().unwrap_err();
        assert!(
            error.contains("no release found on ekkolyth/atlas"),
            "{error}"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn downloads_an_asset_into_the_folder() {
        let fixture = fixture_dir();
        std::fs::write(fixture.join("assets/claude.tar.gz"), b"bundle").unwrap();
        let releases = Releases::at(&serve(fixture.join("assets"), Some("v1.2.3")));
        releases
            .download_release("v1.2.3", "claude.tar.gz", &fixture.join("downloads"))
            .unwrap();
        assert_eq!(
            std::fs::read(fixture.join("downloads/claude.tar.gz")).unwrap(),
            b"bundle"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn names_the_asset_a_download_could_not_find() {
        let fixture = fixture_dir();
        let releases = Releases::at(&serve(fixture.join("assets"), Some("v1.2.3")));
        let error = releases
            .download_release("v1.2.3", "zed.tar.gz", &fixture.join("downloads"))
            .unwrap_err();
        assert!(
            error.contains("zed.tar.gz") && error.contains("v1.2.3"),
            "{error}"
        );
        assert!(!fixture.join("downloads/zed.tar.gz").exists());
        std::fs::remove_dir_all(fixture).unwrap();
    }
}
