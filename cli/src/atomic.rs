use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

static TEMPORARY_FILE_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn write_atomically(
    target: &Path,
    contents: &str,
    before_rename: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let existing_permissions = match std::fs::symlink_metadata(target) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() {
                return Err(format!(
                    "{} must be a regular file, not a symlink or special file",
                    target.display()
                ));
            }
            Some(metadata.permissions())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
            }
            None
        }
        Err(error) => {
            return Err(format!("failed to inspect {}: {error}", target.display()));
        }
    };

    let (temporary_path, mut temporary_file) = create_temporary_file(target)?;
    if let Err(error) = temporary_file.write_all(contents.as_bytes()) {
        return Err(remove_temporary_file(
            &temporary_path,
            format!("failed to write temporary file: {error}"),
        ));
    }
    drop(temporary_file);

    if let Some(permissions) = existing_permissions {
        if let Err(error) = std::fs::set_permissions(&temporary_path, permissions) {
            return Err(remove_temporary_file(
                &temporary_path,
                format!(
                    "failed to preserve permissions on {}: {error}",
                    target.display()
                ),
            ));
        }
    }

    if let Err(error) = before_rename(&temporary_path) {
        return Err(remove_temporary_file(&temporary_path, error));
    }

    if let Err(error) = std::fs::rename(&temporary_path, target) {
        return Err(remove_temporary_file(
            &temporary_path,
            format!("failed to replace {}: {error}", target.display()),
        ));
    }

    Ok(())
}

fn create_temporary_file(target_path: &Path) -> Result<(PathBuf, std::fs::File), String> {
    let directory = target_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    for _ in 0..100 {
        let counter = TEMPORARY_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temporary_path =
            directory.join(format!(".ekko-write-{}-{counter}.tmp", std::process::id()));

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);

        match options.open(&temporary_path) {
            Ok(file) => return Ok((temporary_path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("failed to create temporary file: {error}")),
        }
    }

    Err("failed to create a unique temporary file".into())
}

fn remove_temporary_file(temporary_path: &Path, error: String) -> String {
    match std::fs::remove_file(temporary_path) {
        Ok(()) => error,
        Err(cleanup_error) => format!("{error}; failed to remove temporary file: {cleanup_error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::write_atomically;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn fixture_dir() -> PathBuf {
        let counter = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let fixture = std::env::temp_dir().join(format!(
            "ekko-cli-atomic-test-{}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir(&fixture).unwrap();
        fixture
    }

    #[test]
    fn replaces_an_existing_file() {
        let fixture = fixture_dir();
        let target = fixture.join("thing.json");
        std::fs::write(&target, "old").unwrap();

        write_atomically(&target, "new", |_| Ok(())).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn creates_a_missing_file_and_its_parent() {
        let fixture = fixture_dir();
        let target = fixture.join("nested/deeper/thing.json");

        write_atomically(&target, "fresh", |_| Ok(())).unwrap();

        assert_eq!(std::fs::read_to_string(&target).unwrap(), "fresh");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn rejects_a_non_regular_target() {
        let fixture = fixture_dir();
        let target = fixture.join("a-directory");
        std::fs::create_dir(&target).unwrap();

        let error = write_atomically(&target, "x", |_| Ok(())).unwrap_err();

        assert!(error.contains("regular file"), "{error}");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_symlink_without_following_it() {
        use std::os::unix::fs::symlink;
        let fixture = fixture_dir();
        let linked = fixture.join("real.json");
        let target = fixture.join("link.json");
        std::fs::write(&linked, "untouched").unwrap();
        symlink(&linked, &target).unwrap();

        let error = write_atomically(&target, "x", |_| Ok(())).unwrap_err();

        assert!(error.contains("regular file"), "{error}");
        assert_eq!(std::fs::read_to_string(&linked).unwrap(), "untouched");
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn preserves_existing_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let fixture = fixture_dir();
        let target = fixture.join("thing.json");
        std::fs::write(&target, "old").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();

        write_atomically(&target, "new", |_| Ok(())).unwrap();

        assert_eq!(
            std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn a_failing_callback_leaves_the_target_and_no_temp_file() {
        let fixture = fixture_dir();
        let target = fixture.join("thing.json");
        std::fs::write(&target, "old").unwrap();

        let error = write_atomically(&target, "new", |_| Err("nope".into())).unwrap_err();

        assert_eq!(error, "nope");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "old");
        let leftovers: Vec<_> = std::fs::read_dir(&fixture)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name != "thing.json")
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(fixture).unwrap();
    }
}
