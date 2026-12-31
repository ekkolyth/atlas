#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const REFERENCES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../content/skills/design/references"
);

fn fixture(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "atlas-design-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn atlas(home: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_atlas"))
        .args(args)
        .env("HOME", home)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn search_ranks_rows_from_the_shipped_tables() {
    let home = fixture("search");
    let catalog = format!("{REFERENCES}/catalog");

    let all = stdout(&atlas(
        &home,
        &[
            "design",
            "search",
            "bakery",
            "--catalog",
            &catalog,
            "--limit",
            "20",
        ],
    ));
    for table in ["colors", "products", "ui-reasoning"] {
        assert!(
            all.lines().any(|line| line.starts_with(table)),
            "no {table} row in:\n{all}"
        );
    }

    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn search_limits_the_rows_to_one_table() {
    let home = fixture("one-table");
    let catalog = format!("{REFERENCES}/catalog");

    let fonts = stdout(&atlas(
        &home,
        &[
            "design",
            "search",
            "editorial",
            "serif",
            "--catalog",
            &catalog,
            "--table",
            "typography",
            "--limit",
            "2",
        ],
    ));
    let titles: Vec<&str> = fonts
        .lines()
        .filter(|line| line.starts_with("typography "))
        .collect();
    assert_eq!(titles.len(), 2, "got:\n{fonts}");
    assert!(fonts.contains("Heading Font:"), "got:\n{fonts}");

    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn every_shipped_table_can_be_searched() {
    let home = fixture("tables");
    let catalog = format!("{REFERENCES}/catalog");

    for (table, word) in [
        ("colors", "bakery"),
        ("landing", "hero"),
        ("products", "bakery"),
        ("styles", "swiss"),
        ("typography", "serif"),
        ("ui-reasoning", "bakery"),
    ] {
        let found = stdout(&atlas(
            &home,
            &[
                "design",
                "search",
                word,
                "--catalog",
                &catalog,
                "--table",
                table,
            ],
        ));
        assert!(
            found.lines().any(|line| line.starts_with(table)),
            "no {table} row in:\n{found}"
        );
    }

    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn search_rejects_a_limit_of_zero() {
    let home = fixture("limit");
    let output = atlas(&home, &["design", "search", "bakery", "--limit", "0"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--limit"));
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn search_stops_quietly_when_the_reader_closes_the_pipe() {
    let home = fixture("pipe");
    let mut child = Command::new(env!("CARGO_BIN_EXE_atlas"))
        .args(["design", "search", "app", "--limit", "500", "--catalog"])
        .arg(format!("{REFERENCES}/catalog"))
        .env("HOME", &home)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn copy_check_counts_every_hype_word_the_reference_lists() {
    let home = fixture("hype");
    let prose = fs::read_to_string(format!("{REFERENCES}/copy-tells.md")).unwrap();
    let tells = format!("{REFERENCES}/copy-tells.csv");
    let page = home.join("page.txt");

    for (start, id) in [
        ("- **Hype words:** ", "hype-word"),
        ("- **Weaker hype words,** ", "soft-hype-word"),
    ] {
        let line = prose.lines().find(|line| line.starts_with(start)).unwrap();
        let list = line.trim_start_matches(start);
        let list = list.split_once("claim: ").map_or(list, |(_, list)| list);
        let list = list.split('.').next().unwrap();
        for word in list.split(", ") {
            fs::write(&page, word).unwrap();
            let report = stdout(&atlas(
                &home,
                &[
                    "design",
                    "copy-check",
                    page.to_str().unwrap(),
                    "--tells",
                    &tells,
                ],
            ));
            assert!(
                report.contains(&format!("  {id}  ")),
                "{word:?} has no {id} row, got:\n{report}"
            );
        }
    }
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn copy_check_names_a_short_row_in_the_patterns() {
    let home = fixture("short-row");
    let page = home.join("page.txt");
    fs::write(&page, "Bread\n").unwrap();
    let tells = home.join("tells.csv");
    fs::write(&tells, "id,kind,text,fix\nem-dash,text,—\n").unwrap();

    let output = atlas(
        &home,
        &[
            "design",
            "copy-check",
            page.to_str().unwrap(),
            "--tells",
            tells.to_str().unwrap(),
        ],
    );

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("row 2 has 3 columns but the header has 4"),
        "got: {stderr}"
    );
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn copy_check_leaves_a_company_name_label_alone_in_an_uppercase_html_file() {
    let home = fixture("label");
    let page = home.join("PAGE.HTML");
    fs::write(
        &page,
        "<label class=\"hub\">Company name</label><p>[Company Name]</p>\n",
    )
    .unwrap();
    let tells = format!("{REFERENCES}/copy-tells.csv");

    let report = stdout(&atlas(
        &home,
        &[
            "design",
            "copy-check",
            page.to_str().unwrap(),
            "--tells",
            &tells,
        ],
    ));

    assert!(
        report.starts_with("1 hits across 1 patterns in 4 words"),
        "got:\n{report}"
    );
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn commands_skip_an_install_that_lacks_the_tables_and_prefer_a_recorded_harness() {
    let home = fixture("stale");
    let table = |skills: &str, name: &str| {
        let catalog = home.join(skills).join("design/references/catalog");
        fs::create_dir_all(&catalog).unwrap();
        fs::write(
            catalog.join("styles.csv"),
            format!("No,Style Category\n1,{name} calm\n"),
        )
        .unwrap();
    };
    fs::create_dir_all(home.join(".claude/skills/design/references")).unwrap();
    table(".agents/skills", "Shared");
    let found = stdout(&atlas(&home, &["design", "search", "calm"]));
    assert!(found.contains("Shared calm"), "got:\n{found}");

    table(".claude/skills", "Stale");
    fs::write(
        home.join(".atlas.config.json"),
        r#"{"release":"v0.4.0","harnesses":["codex"],"installed":{}}"#,
    )
    .unwrap();
    let found = stdout(&atlas(&home, &["design", "search", "calm"]));
    assert!(found.contains("Shared calm"), "got:\n{found}");
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn search_rejects_an_unknown_table() {
    let home = fixture("table");
    let catalog = format!("{REFERENCES}/catalog");

    let output = atlas(
        &home,
        &[
            "design",
            "search",
            "bakery",
            "--catalog",
            &catalog,
            "--table",
            "fonts",
        ],
    );

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no table named fonts"), "got: {stderr}");
    assert!(stderr.contains("typography"), "got: {stderr}");
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn copy_check_counts_shipped_patterns_in_the_text_a_visitor_reads() {
    let home = fixture("copy");
    let page = home.join("page.html");
    fs::write(
        &page,
        "<html><head><style>.seamless{}</style></head><body>\n\
         <h1>Bread, baked at five</h1>\n\
         <p>A seamless morning &mdash; elevated.</p>\n\
         <script>const robust = 'powerful'</script>\n\
         <p>It&rsquo;s not just bread.</p>\n\
         </body></html>\n",
    )
    .unwrap();
    let tells = format!("{REFERENCES}/copy-tells.csv");

    let report = stdout(&atlas(
        &home,
        &[
            "design",
            "copy-check",
            page.to_str().unwrap(),
            "--tells",
            &tells,
        ],
    ));

    let count = |id: &str| {
        report
            .lines()
            .find(|line| line.split_whitespace().nth(1) == Some(id))
            .and_then(|line| line.split_whitespace().next())
            .map(str::to_string)
    };
    assert_eq!(count("hype-word").as_deref(), Some("2"), "got:\n{report}");
    assert_eq!(count("em-dash").as_deref(), Some("1"), "got:\n{report}");
    assert_eq!(
        count("stock-phrase").as_deref(),
        Some("1"),
        "got:\n{report}"
    );
    assert!(report.contains("line 3"), "got:\n{report}");
    assert!(
        report.starts_with("5 hits across 4 patterns in 12 words"),
        "got:\n{report}"
    );
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn search_reads_the_design_skill_installed_under_home() {
    let home = fixture("installed");
    let references = home.join(".agents/skills/design/references");
    fs::create_dir_all(references.join("catalog")).unwrap();
    fs::write(
        references.join("catalog/styles.csv"),
        "No,Style Category,Keywords\n1,Swiss,\"grid, calm\"\n",
    )
    .unwrap();

    let found = stdout(&atlas(&home, &["design", "search", "calm"]));

    assert!(found.contains("styles Swiss"), "got:\n{found}");
    assert!(found.contains("Keywords: grid, calm"), "got:\n{found}");
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn copy_check_reads_the_design_skill_installed_under_home() {
    let home = fixture("installed-tells");
    let references = home.join(".agents/skills/design/references");
    fs::create_dir_all(&references).unwrap();
    fs::write(
        references.join("copy-tells.csv"),
        "id,kind,text,fix\nem-dash,text,—,Use a comma.\n",
    )
    .unwrap();
    let page = home.join("page.txt");
    fs::write(&page, "Fresh — daily.\n").unwrap();

    let report = stdout(&atlas(
        &home,
        &["design", "copy-check", page.to_str().unwrap()],
    ));

    assert!(report.contains("em-dash"), "got:\n{report}");
    fs::remove_dir_all(&home).unwrap();
}

#[test]
fn commands_name_where_they_looked_when_the_skill_is_missing() {
    let home = fixture("missing");

    let output = atlas(&home, &["design", "search", "calm"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("~/.claude/skills/design/references"),
        "got: {stderr}"
    );
    assert!(stderr.contains("atlas install"), "got: {stderr}");
    fs::remove_dir_all(&home).unwrap();
}
