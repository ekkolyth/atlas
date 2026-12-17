#![cfg(unix)]

#[path = "support/server.rs"]
mod server;

use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run_atlas(args: &[&str], releases_url: &str, home: &Path, work: &Path) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_atlas"))
        .args(args)
        .current_dir(work)
        .env("ATLAS_RELEASES_URL", releases_url)
        .env("HOME", home)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "atlas {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
#[ignore = "needs real tarballs: ATLAS_E2E_TARBALLS=<dir from `bun run tarball --out <dir>`>"]
fn real_tarballs_install_and_deselect_ecosystems() {
    let tarballs = PathBuf::from(
        std::env::var("ATLAS_E2E_TARBALLS")
            .expect("set ATLAS_E2E_TARBALLS to the directory `bun run tarball --out` wrote"),
    );
    let fixture = std::env::temp_dir().join(format!("atlas-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&fixture);
    let assets = fixture.join("assets");
    let home = fixture.join("home");
    let work = fixture.join("work");
    for dir in [&assets, &home, &work] {
        fs::create_dir_all(dir).unwrap();
    }

    let mut checksums = String::new();
    for name in ["claude.tar.gz", "codex.tar.gz"] {
        let copy = assets.join(name);
        fs::copy(tarballs.join(name), &copy).unwrap();
        let hash = format!("{:x}", Sha256::digest(fs::read(&copy).unwrap()));
        checksums.push_str(&format!("{hash}  {name}\n"));
    }
    fs::write(assets.join("checksums.txt"), checksums).unwrap();
    let url = server::serve(assets, Some("v9.9.9"));

    let skills = home.join(".claude/skills");
    run_atlas(&["install", "--claude", "--rust"], &url, &home, &work);
    assert!(skills.join("rust/SKILL.md").exists());
    for absent in ["nextjs", "zod", "convex", "postgres"] {
        assert!(!skills.join(absent).exists(), "{absent} should not install");
    }

    let output = run_atlas(&["install", "--claude", "--go"], &url, &home, &work);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("skills/rust (retired)"), "{stdout}");
    assert!(!skills.join("rust").exists());

    let golang_rules = work.join(".codex/rules/golang");
    let router = work.join("AGENTS.md");
    run_atlas(&["sync", "--codex", "--go"], &url, &home, &work);
    assert!(golang_rules.join("style.md").exists());
    let routed = fs::read_to_string(&router).unwrap();
    assert!(routed.contains("golang/style.md"));
    assert!(!routed.contains("typescript/style.md"));

    run_atlas(&["sync", "--codex"], &url, &home, &work);
    assert!(golang_rules.join("style.md").exists());

    run_atlas(&["sync", "--codex", "--rust"], &url, &home, &work);
    assert!(!golang_rules.exists());
    assert!(!fs::read_to_string(&router).unwrap().contains("golang/"));

    fs::remove_dir_all(fixture).unwrap();
}
