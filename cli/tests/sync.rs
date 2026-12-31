#![cfg(unix)]

#[path = "support/server.rs"]
mod server;

use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Releases {
    server: String,
}

fn serve_releases(fixture: &Path) -> Releases {
    let assets = fixture.join("assets");
    fs::create_dir(&assets).unwrap();
    let claude = fixture.join("bundle");
    fs::create_dir_all(claude.join("rules")).unwrap();
    fs::write(claude.join("rules/general.md"), "installed rule").unwrap();
    fs::write(
        claude.join("ecosystems.json"),
        include_str!("testdata/empty-ecosystems.json"),
    )
    .unwrap();
    // zed nests its rules under the router, as the release bundles do
    let zed = fixture.join("zed-bundle");
    fs::create_dir_all(zed.join("rules/rules")).unwrap();
    fs::write(zed.join("rules/AGENTS.md"), "router").unwrap();
    fs::write(zed.join("rules/rules/general.md"), "installed rule").unwrap();
    fs::write(
        zed.join("ecosystems.json"),
        include_str!("testdata/empty-ecosystems.json"),
    )
    .unwrap();
    let mut checksums = String::new();
    for (name, bundle) in [("claude", &claude), ("zed", &zed)] {
        let archive = assets.join(format!("{name}.tar.gz"));
        assert!(Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(bundle)
            .arg("rules")
            .arg("ecosystems.json")
            .status()
            .unwrap()
            .success());
        let hash = format!("{:x}", Sha256::digest(fs::read(&archive).unwrap()));
        checksums.push_str(&format!("{hash}  {name}.tar.gz\n"));
    }
    fs::write(assets.join("checksums.txt"), checksums).unwrap();
    let server = server::serve(assets.clone(), Some("v2099.0.0"));
    Releases { server }
}

fn run_atlas(releases: &Releases, target: &Path, home: Option<&Path>) -> Output {
    run_atlas_with(&["sync", "--claude"], releases, target, home)
}

fn run_atlas_with(
    args: &[&str],
    releases: &Releases,
    target: &Path,
    home: Option<&Path>,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_atlas"));
    command
        .args(args)
        .current_dir(target)
        .env("ATLAS_RELEASES_URL", &releases.server);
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
    let releases = serve_releases(&fixture);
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
        let output = run_atlas(&releases, &target, Some(&fixture.join("home")));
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
    let releases = serve_releases(&fixture);
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();

    let output = run_atlas(&releases, &target, None);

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
fn sync_in_the_home_directory_leaves_the_global_record_untouched() {
    let fixture = fixture_dir("ekko-cfg-home-sync");
    let releases = serve_releases(&fixture);
    let home = fixture.join("home");
    fs::create_dir(&home).unwrap();
    let global_record =
        "{\n  \"release\": \"v2099.0.0\",\n  \"harnesses\": [],\n  \"installed\": {}\n}\n";
    fs::write(home.join(".atlas.config.json"), global_record).unwrap();

    let output = run_atlas(&releases, &home, Some(&home));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(home.join(".atlas.config.json")).unwrap(),
        global_record
    );
    assert!(home.join(".agents/atlas/.atlas.config.json").exists());
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn atlas_installs_and_leaves_a_malformed_home_config_untouched() {
    let fixture = fixture_dir("ekko-cfg-bad-config");
    let releases = serve_releases(&fixture);
    let target = fixture.join("plain");
    let home = fixture.join("home");
    fs::create_dir(&target).unwrap();
    fs::create_dir(&home).unwrap();
    let config = home.join(".atlas.config.json");
    fs::write(&config, "{ not json").unwrap();

    let output = run_atlas(&releases, &target, Some(&home));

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

#[test]
fn sync_without_flags_reports_up_to_date_after_a_sync() {
    let fixture = fixture_dir("ekko-cfg-up-to-date");
    let releases = serve_releases(&fixture);
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();
    let home = fixture.join("home");
    assert!(run_atlas(&releases, &target, Some(&home)).status.success());

    let output = run_atlas_with(&["sync"], &releases, &target, Some(&home));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "already up to date (v2099.0.0)\n"
    );
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn sync_without_flags_installs_when_the_record_is_current_but_rules_are_missing() {
    let fixture = fixture_dir("ekko-cfg-fresh-clone");
    let releases = serve_releases(&fixture);
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();
    let home = fixture.join("home");
    assert!(run_atlas(&releases, &target, Some(&home)).status.success());
    fs::remove_dir_all(target.join(".claude")).unwrap();

    let output = run_atlas_with(&["sync"], &releases, &target, Some(&home));

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("already up to date"));
    assert_eq!(
        fs::read_to_string(target.join(".claude/rules/general.md")).unwrap(),
        "installed rule"
    );
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn sync_without_flags_installs_when_only_the_committed_local_layer_is_present() {
    let fixture = fixture_dir("ekko-cfg-fresh-clone-local");
    let releases = serve_releases(&fixture);
    let home = fixture.join("home");
    for (flag, installed_rule) in [
        ("--zed", ".agents/rules/general.md"),
        ("--claude", ".claude/rules/general.md"),
    ] {
        let target = fixture.join(&flag[2..]);
        fs::create_dir(&target).unwrap();
        assert!(
            run_atlas_with(&["sync", flag], &releases, &target, Some(&home))
                .status
                .success()
        );
        fs::remove_file(target.join(installed_rule)).unwrap();
        let local = Path::new(installed_rule).parent().unwrap().join("local");
        fs::create_dir_all(target.join(&local)).unwrap();
        fs::write(target.join(local.join("mine.md")), "committed").unwrap();

        let output = run_atlas_with(&["sync"], &releases, &target, Some(&home));

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !String::from_utf8_lossy(&output.stdout).contains("already up to date"),
            "{flag}"
        );
        assert_eq!(
            fs::read_to_string(target.join(installed_rule)).unwrap(),
            "installed rule"
        );
    }
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn sync_prints_the_install_report_when_the_record_write_fails() {
    let fixture = fixture_dir("ekko-cfg-record-write-fails");
    let releases = serve_releases(&fixture);
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();
    let real_record = fixture.join("real-record.json");
    fs::write(
        &real_record,
        "{\n  \"release\": \"v2000.0.0\",\n  \"harnesses\": [\n    \"claude\"\n  ]\n}\n",
    )
    .unwrap();
    fs::create_dir_all(target.join(".agents/atlas")).unwrap();
    // load follows the link but the atomic write refuses it, so only the save fails
    std::os::unix::fs::symlink(
        &real_record,
        target.join(".agents/atlas/.atlas.config.json"),
    )
    .unwrap();

    let output = run_atlas(&releases, &target, Some(&fixture.join("home")));

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stdout}{stderr}");
    assert!(stdout.contains("v2000.0.0 → v2099.0.0"), "{stdout}");
    assert!(stdout.contains("[claude]"), "{stdout}");
    assert!(stderr.contains("atlas:"), "{stderr}");
    assert!(stderr.contains("must be a regular file"), "{stderr}");
    assert_eq!(
        fs::read_to_string(target.join(".claude/rules/general.md")).unwrap(),
        "installed rule"
    );
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn sync_deselecting_an_ecosystem_removes_its_rules_and_router_lines() {
    let fixture = fixture_dir("ekko-cfg-ecosystems-sync");
    let assets = fixture.join("assets");
    let bundle = fixture.join("zed-bundle");
    fs::create_dir_all(&assets).unwrap();
    fs::create_dir_all(bundle.join("rules/rules/golang")).unwrap();
    fs::write(
        bundle.join("rules/AGENTS.md"),
        "core line\n| `**/*.go` | `<rules>/golang/style.md` <!-- atlas:ecosystem=go --> |\n",
    )
    .unwrap();
    fs::write(bundle.join("rules/rules/general.md"), "installed rule").unwrap();
    fs::write(bundle.join("rules/rules/golang/style.md"), "go style").unwrap();
    fs::write(
        bundle.join("ecosystems.json"),
        r#"{"ecosystems":{"typescript":[],"react":[],"go":["rules/rules/golang/style.md"],"rust":[],"db":[],"lua":[]}}"#,
    )
    .unwrap();
    let archive = assets.join("zed.tar.gz");
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&bundle)
        .arg("rules")
        .arg("ecosystems.json")
        .status()
        .unwrap()
        .success());
    let hash = format!("{:x}", Sha256::digest(fs::read(&archive).unwrap()));
    fs::write(
        assets.join("checksums.txt"),
        format!("{hash}  zed.tar.gz\n"),
    )
    .unwrap();
    let releases = Releases {
        server: server::serve(assets, Some("v2099.0.0")),
    };
    let target = fixture.join("plain");
    fs::create_dir(&target).unwrap();
    let home = fixture.join("home");
    let sync = |flags: &[&str]| {
        let output = run_atlas_with(
            &[&["sync", "--zed"], flags].concat(),
            &releases,
            &target,
            Some(&home),
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };

    sync(&["--go"]);
    assert!(target.join(".agents/rules/golang/style.md").exists());
    assert!(fs::read_to_string(target.join("AGENTS.md"))
        .unwrap()
        .contains("golang/style.md"));

    sync(&[]);
    assert!(target.join(".agents/rules/golang/style.md").exists());
    let kept = fs::read_to_string(target.join(".agents/atlas/.atlas.config.json")).unwrap();
    assert!(kept.contains("\"go\""), "{kept}");

    sync(&["--rust"]);
    assert!(!target.join(".agents/rules/golang").exists());
    assert_eq!(
        fs::read_to_string(target.join("AGENTS.md")).unwrap(),
        "core line\n"
    );
    let record = fs::read_to_string(target.join(".agents/atlas/.atlas.config.json")).unwrap();
    assert!(record.contains("\"rust\""), "{record}");
    assert!(!record.contains("\"go\""), "{record}");
    fs::remove_dir_all(fixture).unwrap();
}
