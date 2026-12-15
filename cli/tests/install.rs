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
    let archive = assets.join("claude.tar.gz");
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&bundle)
        .arg("skills")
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
