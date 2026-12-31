#![cfg(unix)]

#[path = "support/server.rs"]
mod server;

use sha2::{Digest, Sha256};
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn agents_installs_under_home_and_leaves_the_working_directory_alone() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = std::env::temp_dir().join(format!(
        "ekko-cfg-agents-bin-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&fixture);
    fs::create_dir(&fixture).unwrap();
    let bundle = fixture.join("bundle");
    let assets = fixture.join("assets");
    let home = fixture.join("home");
    let work = fixture.join("work");
    fs::create_dir_all(bundle.join("skills/foo")).unwrap();
    for dir in [&assets, &home, &work] {
        fs::create_dir(dir).unwrap();
    }
    fs::write(bundle.join("skills/foo/SKILL.md"), "foo skill").unwrap();
    fs::write(
        bundle.join("ecosystems.json"),
        include_str!("testdata/empty-ecosystems.json"),
    )
    .unwrap();
    let archive = assets.join("claude.tar.gz");
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&bundle)
        .arg("skills")
        .arg("ecosystems.json")
        .status()
        .unwrap()
        .success());
    let hash = format!("{:x}", Sha256::digest(fs::read(&archive).unwrap()));
    fs::write(
        assets.join("checksums.txt"),
        format!("{hash}  claude.tar.gz\n"),
    )
    .unwrap();
    let server = server::serve(assets.clone(), Some("v2099.0.0"));

    let output = Command::new(env!("CARGO_BIN_EXE_atlas"))
        .args(["install", "--claude"])
        .current_dir(&work)
        .env("ATLAS_RELEASES_URL", &server)
        .env("HOME", &home)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(home.join(".claude/skills/foo/SKILL.md")).unwrap(),
        "foo skill"
    );
    assert_eq!(fs::read_dir(&work).unwrap().count(), 0);
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn deselecting_an_ecosystem_retires_its_skills() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = std::env::temp_dir().join(format!(
        "ekko-cfg-ecosystems-bin-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&fixture);
    fs::create_dir(&fixture).unwrap();
    let bundle = fixture.join("bundle");
    let assets = fixture.join("assets");
    let home = fixture.join("home");
    for skill in ["foo", "rust", "postgres"] {
        fs::create_dir_all(bundle.join("skills").join(skill)).unwrap();
        fs::write(bundle.join("skills").join(skill).join("SKILL.md"), skill).unwrap();
    }
    for dir in [&assets, &home] {
        fs::create_dir(dir).unwrap();
    }
    fs::write(
        bundle.join("ecosystems.json"),
        r#"{"ecosystems":{"typescript":[],"react":[],"go":[],"rust":["skills/rust"],"db":["skills/postgres"],"lua":[]}}"#,
    )
    .unwrap();
    let archive = assets.join("claude.tar.gz");
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&bundle)
        .arg("skills")
        .arg("ecosystems.json")
        .status()
        .unwrap()
        .success());
    let hash = format!("{:x}", Sha256::digest(fs::read(&archive).unwrap()));
    fs::write(
        assets.join("checksums.txt"),
        format!("{hash}  claude.tar.gz\n"),
    )
    .unwrap();
    let server = server::serve(assets.clone(), Some("v2099.0.0"));
    let install = |flag: &str| {
        Command::new(env!("CARGO_BIN_EXE_atlas"))
            .args(["install", "--claude", flag])
            .env("ATLAS_RELEASES_URL", &server)
            .env("HOME", &home)
            .output()
            .unwrap()
    };

    let first = install("--rust");
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(home.join(".claude/skills/rust").exists());
    assert!(!home.join(".claude/skills/postgres").exists());

    let second = install("--db");
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    let stdout = String::from_utf8_lossy(&second.stdout);
    assert!(stdout.contains("skills/rust (retired)"), "{stdout}");
    assert!(!home.join(".claude/skills/rust").exists());
    assert!(home.join(".claude/skills/postgres").exists());
    fs::remove_dir_all(fixture).unwrap();
}
