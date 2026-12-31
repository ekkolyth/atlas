use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{ErrorKind, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};

use crate::config::{self, AtlasConfig};
use crate::global::destinations;
use crate::home::{home_dir, tilde};
use crate::swap::{Agent, ALL};
use crate::theme;

const REFERENCES: &str = "design/references";
const CATALOG: &str = "catalog";
const TELLS: &str = "copy-tells.csv";
const ROW_NUMBER: &str = "No";
// markup whose text a visitor never reads as copy
const UNREAD_ELEMENTS: [&str; 5] = ["script", "style", "svg", "code", "pre"];
// a phrase runs through these; any other tag ends it
const INLINE_ELEMENTS: [&str; 26] = [
    "a", "abbr", "b", "bdi", "bdo", "br", "cite", "code", "data", "del", "dfn", "em", "i", "ins",
    "kbd", "mark", "q", "s", "small", "span", "strong", "sub", "sup", "svg", "time", "u",
];
const BLOCK_BREAK: char = '\u{1e}';
const ENTITIES: [(&str, char); 14] = [
    ("nbsp", ' '),
    ("mdash", '—'),
    ("ndash", '–'),
    ("rarr", '→'),
    ("hellip", '…'),
    ("rsquo", '\''),
    ("lsquo", '\''),
    ("apos", '\''),
    ("rdquo", '"'),
    ("ldquo", '"'),
    ("quot", '"'),
    ("lt", '<'),
    ("gt", '>'),
    ("amp", '&'),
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
    #[arg(long, default_value = "5")]
    limit: NonZeroUsize,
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

fn installed_reference(name: &str) -> Result<PathBuf, String> {
    let home = home_dir()?;
    // a harness dropped from the install keeps its old skills on disk, so the
    // recorded ones go first
    let recorded = config::load::<AtlasConfig>(&home)
        .ok()
        .flatten()
        .map(|config| config.harnesses)
        .unwrap_or_default();
    let agents = recorded
        .iter()
        .filter_map(|harness| Agent::from_name(harness))
        .chain(ALL);
    let mut tried = BTreeSet::new();
    for agent in agents {
        for destination in destinations(agent) {
            if destination.payload != "skills" {
                continue;
            }
            let path = home.join(destination.path).join(REFERENCES).join(name);
            if path.exists() {
                return Ok(path);
            }
            tried.insert(tilde(&path, &home));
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
    block: usize,
}

fn words(text: &str) -> Vec<Word> {
    let mut found = Vec::new();
    let mut block = 0;
    for (index, line) in text.lines().enumerate() {
        let line = line.replace('’', "'");
        for (part, run) in line.split(BLOCK_BREAK).enumerate() {
            block += usize::from(part > 0);
            for piece in run.split(|c: char| !c.is_alphanumeric() && c != '\'') {
                let piece = piece.trim_matches('\'');
                if !piece.is_empty() {
                    found.push(Word {
                        text: piece.to_lowercase(),
                        line: index + 1,
                        block,
                    });
                }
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
            let shown: Vec<&str> = table
                .header
                .iter()
                .zip(row)
                .filter(|(name, _)| name.as_str() != ROW_NUMBER)
                .map(|(_, value)| value.as_str())
                .collect();
            for word in words(&shown.join(" ")) {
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

// `atlas design search ... | head` closes the pipe early, which is not a failure
fn print_out(text: &str) -> Result<(), String> {
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("write to stdout: {error}"))
        }
        _ => Ok(()),
    }
}

fn search(args: &SearchArgs) -> Result<(), String> {
    let dir = match &args.catalog {
        Some(dir) => dir.clone(),
        None => installed_reference(CATALOG)?,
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
    let hits = rank(&tables, &args.words.join(" "), args.limit.get());
    if hits.is_empty() {
        return print_out(&format!("no rows match {}\n", args.words.join(" ")));
    }
    let mut out = String::new();
    for hit in hits {
        let mut columns = hit
            .table
            .header
            .iter()
            .zip(hit.row)
            .filter(|(name, value)| name.as_str() != ROW_NUMBER && !value.is_empty());
        if let Some((_, title)) = columns.next() {
            out.push_str(&format!(
                "{} {}\n",
                theme::accent().apply_to(&hit.table.name),
                theme::strong().apply_to(title)
            ));
        }
        for (name, value) in columns {
            let name = theme::muted().apply_to(format!("{name}:"));
            out.push_str(&format!("  {name} {value}\n"));
        }
        out.push('\n');
    }
    print_out(&out)
}

// the length of a tag up to its closing `>`, which a quoted attribute may also hold
fn tag_length(tag: &str) -> Option<usize> {
    let mut quote = None;
    let mut before = ' ';
    for (index, c) in tag.char_indices() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => {}
            None if c == '>' => return Some(index + 1),
            None if before == '=' && (c == '"' || c == '\'') => quote = Some(c),
            None => {}
        }
        if !c.is_whitespace() {
            before = c;
        }
    }
    None
}

fn strip_html(source: &str) -> String {
    let lowered = source.to_ascii_lowercase();
    let mut text = String::with_capacity(source.len());
    let mut at = 0;
    while let Some(offset) = source[at..].find('<') {
        let start = at + offset;
        text.push_str(&decode_entities(&source[at..start]));
        let rest = &lowered[start..];
        if !rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c)) {
            text.push('<');
            at = start + 1;
            continue;
        }
        let name: String = rest[1..]
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let comment = rest.starts_with("<!--");
        let length = if comment {
            rest.find("-->").map(|end| end + 3)
        } else {
            tag_length(rest).and_then(|open| {
                let closed = name == "svg" && rest[..open].ends_with("/>");
                if closed || rest.starts_with("</") || !UNREAD_ELEMENTS.contains(&name.as_str()) {
                    return Some(open);
                }
                let close = open + rest[open..].find(&format!("</{name}"))?;
                Some(close + rest[close..].find('>')? + 1)
            })
        };
        let end = start + length.unwrap_or(rest.len());
        // keep the line breaks so reported line numbers match the file
        text.extend(source[start..end].chars().filter(|c| *c == '\n'));
        text.push(if comment || INLINE_ELEMENTS.contains(&name.as_str()) {
            ' '
        } else {
            BLOCK_BREAK
        });
        at = end;
    }
    text.push_str(&decode_entities(&source[at..]));
    text
}

fn decode_entities(source: &str) -> String {
    let mut text = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find('&') {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        // stopping at the first character no entity name holds keeps a file full
        // of `&` from being rescanned to its end each time
        let decoded = rest[1..]
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '#')
            .filter(|end| rest[1 + end..].starts_with(';'))
            .and_then(|end| Some((entity(&rest[1..1 + end])?, end + 2)));
        let (character, length) = decoded.unwrap_or(('&', 1));
        text.push(character);
        rest = &rest[length..];
    }
    text.push_str(rest);
    text
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16),
            None => number.parse(),
        };
        return code.ok().and_then(char::from_u32);
    }
    ENTITIES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, character)| *character)
}

enum Pattern {
    // a run of words; `*` stands for any one word, a trailing `*` for any ending,
    // and a leading `#` for a number
    Phrase(Vec<String>),
    // exact characters, for punctuation and symbols
    Text(String),
}

struct Tell {
    id: String,
    pattern: Pattern,
    fix: String,
}

// split like the page's words, with `*` and `#` kept as wildcards
fn phrase(text: &str) -> Pattern {
    Pattern::Phrase(
        text.replace('’', "'")
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric() && !"'*#".contains(c))
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

fn fits(word: &str, wanted: &str) -> bool {
    if let Some(end) = wanted.strip_prefix('#') {
        return word
            .strip_suffix(end)
            .is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_numeric()));
    }
    match wanted.strip_suffix('*') {
        Some(start) => word.starts_with(start),
        None => word == wanted,
    }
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
                "phrase" => phrase(&row[text]),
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
        Pattern::Phrase(phrase) => {
            let mut lines = Vec::new();
            let mut at = 0;
            while let Some(window) = words.get(at..at + phrase.len()) {
                let matched = window[0].block == window[window.len() - 1].block
                    && window
                        .iter()
                        .zip(phrase)
                        .all(|(word, wanted)| fits(&word.text, wanted));
                if matched {
                    lines.push(window[0].line);
                }
                // a run such as "no a, no b, no c" is one hit
                at += if matched { phrase.len() } else { 1 };
            }
            lines
        }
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
        None => installed_reference(TELLS)?,
    };
    let tells = read_tells(&path)?;
    let source = fs::read_to_string(&args.file)
        .map_err(|error| format!("read {}: {error}", args.file.display()))?;
    let markup = args.file.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("html") || extension.eq_ignore_ascii_case("htm")
    });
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
    let mut out = format!(
        "{} hits across {} patterns in {} words\n",
        hits,
        found.len(),
        words.len()
    );
    for (tell, mut lines) in found {
        let count = lines.len();
        lines.sort_unstable();
        lines.dedup();
        let lines: Vec<String> = lines.iter().map(usize::to_string).collect();
        out.push_str(&format!(
            "{:>4}  {}  {}\n",
            count,
            theme::accent().apply_to(&tell.id),
            theme::muted().apply_to(format!("line {}", lines.join(", ")))
        ));
        out.push_str(&format!("      {}\n", tell.fix));
    }
    print_out(&out)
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
                "calm dashboard",
                "calm storefront",
                "editorial magazine",
            ])];
            let hits = rank(&tables, "calm magazine", 5);
            assert_eq!(hits[0].row[0], "editorial magazine");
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
        fn puts_the_shorter_of_two_equal_matches_first() {
            let tables = [table(&[
                "magazine with many more words about nothing the reader asked for",
                "magazine grid",
            ])];
            let hits = rank(&tables, "magazine", 5);
            assert_eq!(hits[0].row[0], "magazine grid");
        }

        #[test]
        fn ignores_the_row_number() {
            let numbered = Table {
                name: "styles".into(),
                header: vec!["No".into(), "Name".into()],
                rows: vec![vec!["24".into(), "Swiss".into()]],
            };
            assert!(rank(&[numbered], "24", 5).is_empty());
        }

        #[test]
        fn stops_at_the_limit() {
            let tables = [table(&["shop one", "shop two", "shop three"])];
            assert_eq!(rank(&tables, "shop", 2).len(), 2);
        }
    }

    mod strip_html {
        use super::*;

        fn read(text: &str) -> Vec<String> {
            text.split(|c: char| !c.is_alphanumeric())
                .filter(|word| !word.is_empty())
                .map(str::to_string)
                .collect()
        }

        #[test]
        fn drops_tags_comments_and_unread_elements() {
            let text = strip_html(
                "<h1 class=\"a\">Bread</h1><!-- seamless --><SCRIPT>var seamless</SCRIPT><style>a{}</style><svg><title>hub</title></svg><code>x</code><pre>robust</pre><p>daily</p>",
            );
            assert_eq!(read(&text), ["Bread", "daily"]);
        }

        #[test]
        fn skips_a_closing_bracket_inside_an_attribute() {
            let text = strip_html("<ul class=\"[&>li]:mt-2 !mb-0\" id='a>b'><li>Bread</li></ul>");
            assert_eq!(read(&text), ["Bread"]);
        }

        #[test]
        fn keeps_text_after_a_bare_bracket_or_a_self_closed_svg() {
            let text = strip_html("<p>Under 5 < 10</p><svg class=\"logo\" /><h1>Bread</h1>");
            assert_eq!(read(&text), ["Under", "5", "10", "Bread"]);
        }

        #[test]
        fn decodes_numeric_entities_once() {
            let text = strip_html("it&#x27;s it&#8217;s daily&#33; &amp;lt; &#xZZ; R&D");
            assert_eq!(
                text.split_whitespace().collect::<Vec<_>>(),
                ["it's", "it’s", "daily!", "&lt;", "&#xZZ;", "R&D"]
            );
        }

        #[test]
        fn keeps_line_numbers_and_decodes_entities() {
            let text = strip_html("<style>\na{}\n</style>\n<p>Fast&mdash;really &amp; truly</p>");
            assert_eq!(text.lines().count(), 4);
            assert!(
                text.lines().nth(3).unwrap().contains("Fast—really & truly"),
                "got: {text:?}"
            );
        }
    }

    mod errors {
        use super::*;
        use std::sync::atomic::{AtomicU32, Ordering};

        static NEXT_FIXTURE: AtomicU32 = AtomicU32::new(0);

        struct Fixture(PathBuf);

        impl Fixture {
            fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        fn file(name: &str, contents: &str) -> Fixture {
            let dir = std::env::temp_dir().join(format!(
                "atlas-design-errors-{}-{}",
                std::process::id(),
                NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(name), contents).unwrap();
            Fixture(dir)
        }

        #[test]
        fn a_table_without_a_header() {
            let dir = file("styles.csv", "\n");
            let error = read_table(&dir.path().join("styles.csv")).err().unwrap();
            assert!(error.contains("has no header row"), "got: {error}");
        }

        #[test]
        fn a_row_of_the_wrong_width() {
            let dir = file("styles.csv", "a,b\n1,2\n3\n");
            let error = read_table(&dir.path().join("styles.csv")).err().unwrap();
            assert!(
                error.contains("row 3 has 1 columns but the header has 2"),
                "got: {error}"
            );
        }

        #[test]
        fn a_catalog_without_tables() {
            let dir = file("notes.txt", "a");
            let error = read_catalog(dir.path()).err().unwrap();
            assert!(error.contains("holds no tables"), "got: {error}");
        }

        #[test]
        fn a_patterns_file_missing_a_column() {
            let dir = file("tells.csv", "id,kind,text\na,text,b\n");
            let error = read_tells(&dir.path().join("tells.csv")).err().unwrap();
            assert!(error.contains("has no fix column"), "got: {error}");
        }

        #[test]
        fn an_unknown_pattern_kind() {
            let dir = file("tells.csv", "id,kind,text,fix\nem-dash,regex,b,c\n");
            let error = read_tells(&dir.path().join("tells.csv")).err().unwrap();
            assert!(
                error.contains("em-dash has kind regex; expected phrase or text"),
                "got: {error}"
            );
        }
    }

    mod lines_with {
        use super::*;

        #[test]
        fn counts_one_run_of_three_once() {
            let text = "No setup, no fees, no contracts.";
            let run = phrase("no * no");
            assert_eq!(lines_with(&run, text, &words(text)), vec![1]);
        }

        #[test]
        fn matches_a_hyphenated_phrase_and_a_leading_number() {
            let text = "Cutting-edge ovens bake 10X faster. Relax faster at home.";
            assert_eq!(
                lines_with(&phrase("cutting-edge"), text, &words(text)),
                vec![1]
            );
            assert_eq!(
                lines_with(&phrase("#x faster"), text, &words(text)),
                vec![1]
            );
        }

        #[test]
        fn matches_a_phrase_across_case_curly_quotes_and_a_wildcard() {
            let text = "Plain line\nIt’s not just bread. It's not only cake.";
            let phrase = phrase("it’s not * bread");
            assert_eq!(lines_with(&phrase, text, &words(text)), vec![2]);
        }

        #[test]
        fn stays_inside_one_block_but_crosses_inline_tags() {
            let phrase = phrase("not just");
            let apart = strip_html("<h2>We deliver bread, not</h2><p>Just ask.</p>");
            let together = strip_html("<p>It's not <em>just</em> bread.</p>");
            assert!(lines_with(&phrase, &apart, &words(&apart)).is_empty());
            assert_eq!(lines_with(&phrase, &together, &words(&together)), vec![1]);
        }

        #[test]
        fn matches_any_ending_after_a_trailing_star() {
            let text = "We elevate bread.\nElevating cake since 2019.\nAn elevator.";
            let phrase = phrase("elevat*");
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
