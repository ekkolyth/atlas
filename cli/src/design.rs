use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};

use crate::global::destinations;
use crate::home::{home_dir, tilde};
use crate::swap::ALL;
use crate::theme;

const REFERENCES: &str = "design/references";
const CATALOG: &str = "catalog";
const TELLS: &str = "copy-tells.csv";
// markup whose text a visitor never reads as copy
const UNREAD_ELEMENTS: [&str; 5] = ["script", "style", "svg", "code", "pre"];
const ENTITIES: [(&str, &str); 16] = [
    ("&nbsp;", " "),
    ("&mdash;", "—"),
    ("&#8212;", "—"),
    ("&#x2014;", "—"),
    ("&ndash;", "–"),
    ("&rarr;", "→"),
    ("&hellip;", "…"),
    ("&rsquo;", "'"),
    ("&lsquo;", "'"),
    ("&#39;", "'"),
    ("&apos;", "'"),
    ("&rdquo;", "\""),
    ("&ldquo;", "\""),
    ("&quot;", "\""),
    ("&lt;", "<"),
    ("&gt;", ">"),
];

#[derive(Args)]
pub struct DesignArgs {
    #[command(subcommand)]
    command: DesignCommand,
}

#[derive(Subcommand)]
enum DesignCommand {
    /// Search the design catalog tables
    Search(SearchArgs),
    /// Count the patterns of model-written copy in an HTML or text file
    CopyCheck(CopyCheckArgs),
}

#[derive(Args)]
struct SearchArgs {
    #[arg(required = true)]
    words: Vec<String>,
    /// Search one table only
    #[arg(long)]
    table: Option<String>,
    #[arg(long, default_value_t = 5)]
    limit: usize,
    /// Read the tables from this folder instead of the installed design skill
    #[arg(long)]
    catalog: Option<PathBuf>,
}

#[derive(Args)]
struct CopyCheckArgs {
    file: PathBuf,
    /// Read the patterns from this file instead of the installed design skill
    #[arg(long)]
    tells: Option<PathBuf>,
}

pub fn run(args: &DesignArgs) -> Result<(), String> {
    match &args.command {
        DesignCommand::Search(args) => search(args),
        DesignCommand::CopyCheck(args) => copy_check(args),
    }
}

fn installed_references() -> Result<PathBuf, String> {
    let home = home_dir()?;
    let mut tried = BTreeSet::new();
    for agent in ALL {
        for destination in destinations(agent) {
            if destination.payload != "skills" {
                continue;
            }
            let dir = home.join(destination.path).join(REFERENCES);
            if dir.is_dir() {
                return Ok(dir);
            }
            tried.insert(tilde(&dir, &home));
        }
    }
    Err(format!(
        "the design skill is not installed (looked in {}); run `atlas install`",
        tried.into_iter().collect::<Vec<_>>().join(", ")
    ))
}

fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = false,
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows.retain(|row| row.iter().any(|field| !field.is_empty()));
    rows
}

struct Table {
    name: String,
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn read_table(path: &Path) -> Result<Table, String> {
    let text =
        fs::read_to_string(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    let mut rows = parse_csv(&text);
    if rows.is_empty() {
        return Err(format!("{} has no header row", path.display()));
    }
    let header = rows.remove(0);
    if let Some(index) = rows.iter().position(|row| row.len() != header.len()) {
        return Err(format!(
            "{} row {} has {} columns but the header has {}",
            path.display(),
            index + 2,
            rows[index].len(),
            header.len()
        ));
    }
    let name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Table { name, header, rows })
}

fn read_catalog(dir: &Path) -> Result<Vec<Table>, String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "csv"))
        .collect();
    paths.sort();
    if paths.is_empty() {
        return Err(format!("{} holds no tables", dir.display()));
    }
    paths.iter().map(|path| read_table(path)).collect()
}

struct Word {
    text: String,
    line: usize,
}

fn words(text: &str) -> Vec<Word> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.replace('’', "'");
        for piece in line.split(|c: char| !c.is_alphanumeric() && c != '\'') {
            let piece = piece.trim_matches('\'');
            if !piece.is_empty() {
                found.push(Word {
                    text: piece.to_lowercase(),
                    line: index + 1,
                });
            }
        }
    }
    found
}

struct Hit<'a> {
    table: &'a Table,
    row: &'a [String],
    score: f64,
}

// BM25 with the usual constants, so a rare word counts for more than a common
// one and a long row doesn't win on length alone
fn rank<'a>(tables: &'a [Table], query: &str, limit: usize) -> Vec<Hit<'a>> {
    let terms: BTreeSet<String> = words(query).into_iter().map(|word| word.text).collect();
    let mut rows = Vec::new();
    for table in tables {
        for row in &table.rows {
            let mut counts: BTreeMap<String, usize> = BTreeMap::new();
            let mut length = 0usize;
            for word in words(&row.join(" ")) {
                length += 1;
                if terms.contains(&word.text) {
                    *counts.entry(word.text).or_default() += 1;
                }
            }
            rows.push((table, row, counts, length));
        }
    }
    let total = rows.len() as f64;
    let average = rows.iter().map(|row| row.3).sum::<usize>() as f64 / total.max(1.0);
    let mut hits: Vec<Hit> = rows
        .iter()
        .map(|(table, row, counts, length)| {
            let score = terms
                .iter()
                .map(|term| {
                    let frequency = counts.get(term).copied().unwrap_or(0) as f64;
                    let holders = rows.iter().filter(|row| row.2.contains_key(term)).count() as f64;
                    let rarity = ((total - holders + 0.5) / (holders + 0.5) + 1.0).ln();
                    let weight = 1.5 * (0.25 + 0.75 * *length as f64 / average.max(1.0));
                    rarity * frequency * 2.5 / (frequency + weight)
                })
                .sum();
            Hit { table, row, score }
        })
        .filter(|hit| hit.score > 0.0)
        .collect();
    hits.sort_by(|a, b| b.score.total_cmp(&a.score));
    hits.truncate(limit);
    hits
}

fn search(args: &SearchArgs) -> Result<(), String> {
    let dir = match &args.catalog {
        Some(dir) => dir.clone(),
        None => installed_references()?.join(CATALOG),
    };
    let mut tables = read_catalog(&dir)?;
    if let Some(wanted) = &args.table {
        let names: Vec<String> = tables.iter().map(|table| table.name.clone()).collect();
        tables.retain(|table| &table.name == wanted);
        if tables.is_empty() {
            return Err(format!(
                "no table named {wanted}; the tables are {}",
                names.join(", ")
            ));
        }
    }
    let hits = rank(&tables, &args.words.join(" "), args.limit);
    if hits.is_empty() {
        println!("no rows match {}", args.words.join(" "));
        return Ok(());
    }
    for hit in hits {
        let mut columns = hit
            .table
            .header
            .iter()
            .zip(hit.row)
            .filter(|(name, value)| name.as_str() != "No" && !value.is_empty());
        if let Some((_, title)) = columns.next() {
            println!(
                "{} {}",
                theme::accent().apply_to(&hit.table.name),
                console::Style::new().bold().apply_to(title)
            );
        }
        for (name, value) in columns {
            println!("  {} {value}", theme::muted().apply_to(format!("{name}:")));
        }
        println!();
    }
    Ok(())
}

fn strip_html(source: &str) -> String {
    let lowered = source.to_ascii_lowercase();
    let mut text = String::with_capacity(source.len());
    let mut at = 0;
    while let Some(offset) = source[at..].find('<') {
        let start = at + offset;
        text.push_str(&source[at..start]);
        let rest = &lowered[start..];
        let length = if rest.starts_with("<!--") {
            rest.find("-->").map(|end| end + 3)
        } else {
            let name: String = rest[1..]
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            let close = if UNREAD_ELEMENTS.contains(&name.as_str()) {
                rest.find(&format!("</{name}")).unwrap_or(rest.len())
            } else {
                0
            };
            rest[close..].find('>').map(|end| close + end + 1)
        };
        let end = start + length.unwrap_or(rest.len());
        // keep the line breaks so reported line numbers match the file
        text.extend(source[start..end].chars().filter(|c| *c == '\n'));
        text.push(' ');
        at = end;
    }
    text.push_str(&source[at..]);
    for (entity, character) in ENTITIES {
        text = text.replace(entity, character);
    }
    text.replace("&amp;", "&")
}

enum Pattern {
    // a run of words; `*` stands for any one word, and a trailing `*` for any ending
    Phrase(Vec<String>),
    // exact characters, for punctuation and symbols
    Text(String),
}

struct Tell {
    id: String,
    pattern: Pattern,
    fix: String,
}

fn read_tells(path: &Path) -> Result<Vec<Tell>, String> {
    let table = read_table(path)?;
    let column = |name: &str| {
        table
            .header
            .iter()
            .position(|header| header == name)
            .ok_or_else(|| format!("{} has no {name} column", path.display()))
    };
    let (id, kind, text, fix) = (
        column("id")?,
        column("kind")?,
        column("text")?,
        column("fix")?,
    );
    table
        .rows
        .iter()
        .map(|row| {
            let pattern = match row[kind].as_str() {
                "phrase" => Pattern::Phrase(
                    row[text]
                        .split_whitespace()
                        .map(|word| word.replace('’', "'").to_lowercase())
                        .collect(),
                ),
                "text" => Pattern::Text(row[text].clone()),
                other => {
                    return Err(format!(
                        "{} row {} has kind {other}; expected phrase or text",
                        path.display(),
                        row[id]
                    ))
                }
            };
            Ok(Tell {
                id: row[id].clone(),
                pattern,
                fix: row[fix].clone(),
            })
        })
        .collect()
}

fn lines_with(pattern: &Pattern, text: &str, words: &[Word]) -> Vec<usize> {
    match pattern {
        Pattern::Phrase(phrase) if phrase.is_empty() => Vec::new(),
        Pattern::Phrase(phrase) => words
            .windows(phrase.len())
            .filter(|window| {
                window
                    .iter()
                    .zip(phrase)
                    .all(|(word, wanted)| match wanted.strip_suffix('*') {
                        Some(start) => word.text.starts_with(start),
                        None => &word.text == wanted,
                    })
            })
            .map(|window| window[0].line)
            .collect(),
        Pattern::Text(wanted) if wanted.is_empty() => Vec::new(),
        Pattern::Text(wanted) => text
            .lines()
            .enumerate()
            .flat_map(|(index, line)| std::iter::repeat_n(index + 1, line.matches(wanted).count()))
            .collect(),
    }
}

fn copy_check(args: &CopyCheckArgs) -> Result<(), String> {
    let path = match &args.tells {
        Some(path) => path.clone(),
        None => installed_references()?.join(TELLS),
    };
    let tells = read_tells(&path)?;
    let source = fs::read_to_string(&args.file)
        .map_err(|error| format!("read {}: {error}", args.file.display()))?;
    let markup = args
        .file
        .extension()
        .is_some_and(|extension| extension == "html" || extension == "htm");
    let text = if markup { strip_html(&source) } else { source };
    let words = words(&text);

    // several rows share an id, one per wording of the same pattern
    let mut found: Vec<(&Tell, Vec<usize>)> = Vec::new();
    for tell in &tells {
        let lines = lines_with(&tell.pattern, &text, &words);
        if lines.is_empty() {
            continue;
        }
        match found.iter_mut().find(|(first, _)| first.id == tell.id) {
            Some((_, all)) => all.extend(lines),
            None => found.push((tell, lines)),
        }
    }
    let hits: usize = found.iter().map(|(_, lines)| lines.len()).sum();
    println!(
        "{} hits across {} patterns in {} words",
        hits,
        found.len(),
        words.len()
    );
    for (tell, mut lines) in found {
        let count = lines.len();
        lines.sort_unstable();
        lines.dedup();
        let lines: Vec<String> = lines.iter().map(usize::to_string).collect();
        println!(
            "{:>4}  {}  {}",
            count,
            theme::accent().apply_to(&tell.id),
            theme::muted().apply_to(format!("line {}", lines.join(", ")))
        );
        println!("      {}", tell.fix);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod parse_csv {
        use super::*;

        #[test]
        fn keeps_commas_quotes_and_line_breaks_inside_a_quoted_field() {
            let rows = parse_csv("a,b\n\"one, \"\"two\"\"\nthree\",4\n");
            assert_eq!(
                rows,
                vec![
                    vec!["a".to_string(), "b".to_string()],
                    vec!["one, \"two\"\nthree".to_string(), "4".to_string()],
                ]
            );
        }

        #[test]
        fn drops_blank_lines_and_carriage_returns() {
            let rows = parse_csv("a,b\r\n\r\n1,2");
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[1], vec!["1".to_string(), "2".to_string()]);
        }

        #[test]
        fn keeps_an_empty_last_field() {
            assert_eq!(parse_csv("a,\n")[0], vec!["a".to_string(), String::new()]);
        }
    }

    mod rank {
        use super::*;

        fn table(rows: &[&str]) -> Table {
            Table {
                name: "styles".into(),
                header: vec!["Name".into()],
                rows: rows.iter().map(|row| vec![row.to_string()]).collect(),
            }
        }

        #[test]
        fn puts_the_row_holding_the_rarer_word_first() {
            let tables = [table(&[
                "calm dashboard for banking",
                "calm editorial magazine",
                "calm storefront",
            ])];
            let hits = rank(&tables, "calm magazine", 5);
            assert_eq!(hits[0].row[0], "calm editorial magazine");
            assert_eq!(hits.len(), 3);
        }

        #[test]
        fn leaves_out_rows_that_share_no_word() {
            let tables = [table(&["banking dashboard", "bakery storefront"])];
            let hits = rank(&tables, "Bakery", 5);
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].row[0], "bakery storefront");
        }

        #[test]
        fn stops_at_the_limit() {
            let tables = [table(&["shop one", "shop two", "shop three"])];
            assert_eq!(rank(&tables, "shop", 2).len(), 2);
        }
    }

    mod strip_html {
        use super::*;

        #[test]
        fn drops_tags_comments_and_unread_elements() {
            let text = strip_html(
                "<h1 class=\"a\">Bread</h1><!-- seamless --><SCRIPT>var seamless</SCRIPT><code>x</code><p>daily</p>",
            );
            assert_eq!(
                text.split_whitespace().collect::<Vec<_>>(),
                ["Bread", "daily"]
            );
        }

        #[test]
        fn keeps_line_numbers_and_decodes_entities() {
            let text = strip_html("<style>\na{}\n</style>\n<p>Fast&mdash;really &amp; truly</p>");
            assert_eq!(text.lines().count(), 4);
            assert!(text.lines().nth(3).unwrap().contains("Fast—really & truly"));
        }
    }

    mod lines_with {
        use super::*;

        #[test]
        fn matches_a_phrase_across_case_curly_quotes_and_a_wildcard() {
            let text = "Plain line\nIt’s not just bread. It's not only cake.";
            let phrase = Pattern::Phrase(vec![
                "it's".into(),
                "not".into(),
                "*".into(),
                "bread".into(),
            ]);
            assert_eq!(lines_with(&phrase, text, &words(text)), vec![2]);
        }

        #[test]
        fn matches_any_ending_after_a_trailing_star() {
            let text = "We elevate bread.\nElevating cake since 2019.\nAn elevator.";
            let phrase = Pattern::Phrase(vec!["elevat*".into()]);
            assert_eq!(lines_with(&phrase, text, &words(text)), vec![1, 2, 3]);
        }

        #[test]
        fn counts_every_occurrence_of_exact_text() {
            let text = "one — two — three\nfour\nfive —";
            let dash = Pattern::Text("—".into());
            assert_eq!(lines_with(&dash, text, &words(text)), vec![1, 1, 3]);
        }
    }
}
