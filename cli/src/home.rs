use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn home_path(home: Option<OsString>) -> Result<PathBuf, String> {
    let home = home.ok_or_else(|| "HOME environment variable is not set".to_string())?;
    if home.is_empty() {
        return Err("HOME environment variable is empty".into());
    }

    let home = PathBuf::from(home);
    if !home.is_absolute() {
        return Err("HOME environment variable must be an absolute path".into());
    }
    Ok(home)
}

pub fn home_dir() -> Result<PathBuf, String> {
    home_path(std::env::var_os("HOME"))
}

pub(crate) fn tilde(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod tilde {
        use super::*;

        #[test]
        fn abbreviates_a_path_under_home() {
            assert_eq!(
                tilde(Path::new("/h/.claude/skills"), Path::new("/h")),
                "~/.claude/skills"
            );
        }

        #[test]
        fn returns_a_bare_tilde_for_home_itself() {
            assert_eq!(tilde(Path::new("/h"), Path::new("/h")), "~");
        }

        #[test]
        fn leaves_a_path_outside_home_unchanged() {
            assert_eq!(tilde(Path::new("/other/x"), Path::new("/h")), "/other/x");
        }
    }

    mod home_path {
        use super::*;

        #[test]
        fn errors_when_home_is_unset() {
            assert_eq!(
                home_path(None),
                Err("HOME environment variable is not set".to_string())
            );
        }

        #[test]
        fn errors_when_home_is_empty() {
            let error = home_path(Some("".into())).unwrap_err();
            assert!(error.contains("empty"), "got: {error}");
        }

        #[test]
        fn errors_when_home_is_relative() {
            let error = home_path(Some("relative/dir".into())).unwrap_err();
            assert!(error.contains("absolute"), "got: {error}");
        }

        #[test]
        fn returns_an_absolute_home() {
            assert_eq!(home_path(Some("/h".into())), Ok(PathBuf::from("/h")));
        }
    }
}
