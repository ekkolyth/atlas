use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const REPO: &str = "ekkolyth/atlas";

const EXEC_BUSY_RETRIES: u32 = 20;

fn is_text_file_busy(error: &std::io::Error) -> bool {
    error.raw_os_error() == Some(26)
}

// a shim written and made executable moments ago can report ETXTBSY when a
// sibling thread's fork still holds its writable fd open across our execve;
// the condition is transient, so retry rather than surface it (rust #69386)
fn retry_while_busy<T>(mut attempt: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut tries = 0;
    loop {
        match attempt() {
            Err(error) if is_text_file_busy(&error) && tries < EXEC_BUSY_RETRIES => {
                tries += 1;
                // the fork holding the fd execs imminently; wait for it to clear
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            result => return result,
        }
    }
}

fn output_with_retry(build: impl Fn() -> Command) -> std::io::Result<Output> {
    retry_while_busy(|| build().output())
}

pub struct Gh {
    program: PathBuf,
    env: Vec<(String, String)>,
}

impl Gh {
    pub fn new() -> Self {
        Self {
            program: PathBuf::from("gh"),
            env: Vec::new(),
        }
    }

    #[cfg(test)]
    fn with_program(program: PathBuf) -> Self {
        Self {
            program,
            env: Vec::new(),
        }
    }

    #[cfg(test)]
    pub fn with_program_and_env(program: PathBuf, env: Vec<(String, String)>) -> Self {
        Self { program, env }
    }

    pub fn ensure_ready(&self) -> Result<(), String> {
        let version = output_with_retry(|| {
            let mut command = Command::new(&self.program);
            command
                .arg("--version")
                .envs(self.env.iter().map(|(k, v)| (k, v)));
            command
        });
        match version {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(
                    "gh is not installed — install it with `brew install gh` or from https://cli.github.com".into(),
                );
            }
            Err(error) => return Err(format!("failed to run gh: {error}")),
            Ok(output) if !output.status.success() => {
                return Err(format!(
                    "gh --version failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            Ok(_) => {}
        }

        let auth = output_with_retry(|| {
            let mut command = Command::new(&self.program);
            command
                .args(["auth", "status"])
                .envs(self.env.iter().map(|(k, v)| (k, v)));
            command
        })
        .map_err(|error| format!("failed to run gh auth status: {error}"))?;
        if !auth.status.success() {
            return Err(format!(
                "gh is not authenticated — run: gh auth login ({})",
                String::from_utf8_lossy(&auth.stderr).trim()
            ));
        }
        Ok(())
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = output_with_retry(|| {
            let mut command = Command::new(&self.program);
            command
                .args(args)
                .envs(self.env.iter().map(|(k, v)| (k, v)));
            command
        })
        .map_err(|error| format!("failed to run gh {}: {error}", args.join(" ")))?;
        if !output.status.success() {
            return Err(format!(
                "gh {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn release_tags(&self) -> Result<Vec<String>, String> {
        self.run(&[
            "api",
            &format!("repos/{REPO}/releases"),
            "--jq",
            ".[].tag_name",
        ])
        .map(|out| out.lines().map(str::to_string).collect())
    }

    pub fn download_release(&self, tag: &str, pattern: &str, dir: &Path) -> Result<(), String> {
        self.run(&[
            "release",
            "download",
            tag,
            "--repo",
            REPO,
            "--pattern",
            pattern,
            "--dir",
            &dir.display().to_string(),
        ])
        .map(|_| ())
    }
}

impl Default for Gh {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Gh;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture =
            std::env::temp_dir().join(format!("ekko-cli-gh-test-{}-{counter}", std::process::id()));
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

    fn text_file_busy() -> std::io::Error {
        std::io::Error::from_raw_os_error(26)
    }

    #[test]
    fn retry_recovers_from_transient_text_file_busy() {
        let calls = std::cell::Cell::new(0);
        let result = super::retry_while_busy(|| {
            let n = calls.get();
            calls.set(n + 1);
            if n < 2 {
                Err(text_file_busy())
            } else {
                Ok(n)
            }
        });
        assert_eq!(result.unwrap(), 2);
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn retry_gives_up_when_busy_never_clears() {
        let calls = std::cell::Cell::new(0);
        let result = super::retry_while_busy(|| {
            calls.set(calls.get() + 1);
            Err::<(), _>(text_file_busy())
        });
        assert_eq!(result.unwrap_err().raw_os_error(), Some(26));
        assert_eq!(calls.get(), super::EXEC_BUSY_RETRIES + 1);
    }

    #[test]
    fn missing_gh_reports_install_hint() {
        let gh = Gh::with_program("/nonexistent/gh".into());
        let error = gh.ensure_ready().unwrap_err();
        assert!(error.contains("not installed"), "{error}");
        assert!(error.contains("cli.github.com"), "{error}");
    }

    #[test]
    fn unauthenticated_gh_reports_login_hint() {
        let fixture = fixture_dir();
        let shim = write_shim(
            &fixture,
            r#"if [ "$1" = "auth" ]; then echo "not logged in" >&2; exit 1; fi
echo "gh version 2.0.0""#,
        );
        let error = Gh::with_program(shim).ensure_ready().unwrap_err();
        assert!(error.contains("gh auth login"), "{error}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn ready_when_version_and_auth_succeed() {
        let fixture = fixture_dir();
        let shim = write_shim(&fixture, "echo ok");
        assert!(Gh::with_program(shim).ensure_ready().is_ok());
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn release_tags_returns_stdout_lines() {
        let fixture = fixture_dir();
        let shim = write_shim(
            &fixture,
            r#"printf 'extension-20260812-161630\ncli-20260810-120000\n'"#,
        );
        assert_eq!(
            Gh::with_program(shim).release_tags().unwrap(),
            vec![
                "extension-20260812-161630".to_string(),
                "cli-20260810-120000".to_string()
            ]
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn failed_command_surfaces_stderr() {
        let fixture = fixture_dir();
        let shim = write_shim(&fixture, r#"echo "api error: boom" >&2; exit 1"#);
        let error = Gh::with_program(shim).release_tags().unwrap_err();
        assert!(error.contains("boom"), "{error}");
        std::fs::remove_dir_all(fixture).unwrap();
    }
}
