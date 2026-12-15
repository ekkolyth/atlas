#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Shim {
    assets: PathBuf,
    path: OsString,
}

fn shim_gh(fixture: &Path) -> Shim {
    let bundle = fixture.join("bundle");
    let assets = fixture.join("assets");
    let bin = fixture.join("bin");
    fs::create_dir_all(bundle.join("rules")).unwrap();
    fs::create_dir(&assets).unwrap();
    fs::create_dir(&bin).unwrap();
    fs::write(bundle.join("rules/general.md"), "installed rule").unwrap();
    let archive = assets.join("claude.tar.gz");
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&bundle)
        .arg("rules")
        .status()
        .unwrap()
        .success());
    let hash = format!("{:x}", Sha256::digest(fs::read(&archive).unwrap()));
    fs::write(
        assets.join("checksums.txt"),
        format!("{hash}  claude.tar.gz\n"),
    )
    .unwrap();
    let shim = bin.join("gh");
    fs::write(
        &shim,
        r#"#!/bin/sh
case "$1" in
  --version|auth) exit 0 ;;
  api) echo v2099.0.0 ;;
  release)
    while [ $# -gt 0 ]; do
      case "$1" in
        --dir) destination="$2"; shift 2 ;;
        --pattern) asset="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    cp "$ATLAS_TEST_ASSETS/$asset" "$destination/"
    ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let path = std::env::join_paths(paths).unwrap();
    Shim { assets, path }
}

fn run_atlas(shim: &Shim, target: &Path, home: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_atlas"));
    command
        .args(["init", "--claude"])
        .current_dir(target)
        .env("PATH", &shim.path)
        .env("ATLAS_TEST_ASSETS", &shim.assets);
    match home {
        Some(home) => command.env("HOME", home),
        None => command.env_remove("HOME"),
    };
    command.output().unwrap()
}

fn fixture_dir(name: &str) -> PathBuf {
    let fixture = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&fixture);
    fs::create_dir(&fixture).unwrap();
    fixture
}

#[test]
fn atlas_installs_in_the_working_directory_with_or_without_a_repo() {
    let fixture = fixture_dir("ekko-cfg-cwd");
    let shim = shim_gh(&fixture);
    let repo = fixture.join("repo");
    fs::create_dir(&repo).unwrap();
    assert!(Command::new("git")
        .arg("init")
        .arg("--quiet")
        .arg(&repo)
        .status()
        .unwrap()
        .success());
    for target in [fixture.join("plain"), repo.join("nested")] {
        fs::create_dir(&target).unwrap();
        let output = run_atlas(&shim, &target, Some(&fixture.join("home")));
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(target.join(".claude/rules/general.md")).unwrap(),
            "installed rule"
        );
        assert!(!repo.join(".claude").exists());
        assert!(!fixture.join(".claude").exists());
        assert!(!fixture.join("home").exists());
    }
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn atlas_installs_without_a_home_variable() {
    let fixture = fixture_dir("ekko-cfg-no-home");
    let shim = shim_gh(&fixture);
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();

    let output = run_atlas(&shim, &target, None);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(target.join(".claude/rules/general.md")).unwrap(),
        "installed rule"
    );
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn atlas_installs_and_leaves_a_malformed_home_config_untouched() {
    let fixture = fixture_dir("ekko-cfg-bad-config");
    let shim = shim_gh(&fixture);
    let target = fixture.join("plain");
    let home = fixture.join("home");
    fs::create_dir(&target).unwrap();
    fs::create_dir(&home).unwrap();
    let config = home.join(".atlas.config.json");
    fs::write(&config, "{ not json").unwrap();

    let output = run_atlas(&shim, &target, Some(&home));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&config).unwrap(), b"{ not json");
    assert_eq!(
        fs::read_to_string(target.join(".claude/rules/general.md")).unwrap(),
        "installed rule"
    );
    fs::remove_dir_all(fixture).unwrap();
}
