#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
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
fn search_ranks_rows_from_every_shipped_table() {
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
fn commands_read_the_design_skill_installed_under_home() {
    let home = fixture("installed");
    let references = home.join(".agents/skills/design/references");
    fs::create_dir_all(references.join("catalog")).unwrap();
    fs::write(
        references.join("catalog/styles.csv"),
        "No,Style Category,Keywords\n1,Swiss,\"grid, calm\"\n",
    )
    .unwrap();
    fs::write(
        references.join("copy-tells.csv"),
        "id,kind,text,fix\nem-dash,text,—,Use a comma.\n",
    )
    .unwrap();
    let page = home.join("page.txt");
    fs::write(&page, "Fresh — daily.\n").unwrap();

    let found = stdout(&atlas(&home, &["design", "search", "calm"]));
    let report = stdout(&atlas(
        &home,
        &["design", "copy-check", page.to_str().unwrap()],
    ));

    assert!(found.contains("styles Swiss"), "got:\n{found}");
    assert!(found.contains("Keywords: grid, calm"), "got:\n{found}");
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
