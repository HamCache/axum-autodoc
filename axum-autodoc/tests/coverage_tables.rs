#![allow(clippy::panic)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn table_names(guide: &str, marker: &str) -> Vec<String> {
    let mut lines = guide.lines().skip_while(|l| l.trim_end() != marker);
    assert!(lines.next().is_some(), "heading {marker:?} not found");
    let mut names: Vec<String> = Vec::new();
    let mut rows = 0;
    let mut in_table = false;
    for line in lines {
        let line = line.trim();
        if !line.starts_with('|') {
            if in_table {
                break;
            }
            continue;
        }
        in_table = true;
        rows += 1;
        if rows <= 2 {
            continue;
        }
        let first = line.trim_start_matches('|').split('|').next().unwrap_or("");
        for (i, span) in first.split('`').enumerate() {
            if i % 2 == 1 && !names.iter().any(|n| n == span) {
                names.push(span.to_owned());
            }
        }
    }
    names
}

fn wire_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("name: \"")
                .and_then(|r| r.strip_suffix("\","))
                .map(str::to_owned)
        })
        .collect()
}

fn parity_rows(source: &str) -> Vec<String> {
    source
        .lines()
        .skip_while(|l| !l.starts_with("const ROWS: &[&str] = &["))
        .skip(1)
        .take_while(|l| l.trim() != "];")
        .filter_map(|l| {
            l.trim()
                .strip_prefix('"')
                .and_then(|r| r.strip_suffix("\","))
                .map(str::to_owned)
        })
        .collect()
}

fn set(names: &[String]) -> BTreeSet<String> {
    names.iter().cloned().collect()
}

fn only_in(left: &BTreeSet<String>, right: &BTreeSet<String>) -> Vec<String> {
    left.difference(right).cloned().collect()
}

struct Sources {
    extractors: Vec<String>,
    responses: Vec<String>,
    own_responses: Vec<String>,
    errors: Vec<String>,
    wire: BTreeSet<String>,
    rows: Vec<String>,
}

fn sources() -> Sources {
    let guide = read("../docs/guide/inference.md");
    Sources {
        extractors: table_names(&guide, "### Extractors"),
        responses: table_names(&guide, "### Responses"),
        own_responses: table_names(&guide, "## Responses"),
        errors: table_names(&guide, "### Errors"),
        wire: wire_names(&read("tests/wire_truth.rs")),
        rows: parity_rows(&read("tests/doc_parity.rs")),
    }
}

#[test]
fn wire_rows_match_the_responses_and_errors_tables() {
    let s = sources();
    let tables: BTreeSet<String> = set(&s.responses).union(&set(&s.errors)).cloned().collect();
    let known: BTreeSet<String> = tables.union(&set(&s.own_responses)).cloned().collect();
    let missing_wire = only_in(&tables, &s.wire);
    let missing_tables = only_in(&s.wire, &known);
    assert!(
        missing_wire.is_empty() && missing_tables.is_empty(),
        "tests/wire_truth.rs and the Responses and Errors tables of docs/guide/inference.md differ\n\
         in the tables, with no wire row: {missing_wire:?}\n\
         in the wire rows, in no table: {missing_tables:?}"
    );
}

#[test]
fn wire_rows_cover_the_guides_own_responses_table() {
    let s = sources();
    let missing_wire = only_in(&set(&s.own_responses), &s.wire);

    assert!(
        missing_wire.is_empty(),
        "the `## Responses` table of docs/guide/inference.md lists types with no wire row in \
         tests/wire_truth.rs: {missing_wire:?}"
    );
}

#[test]
fn parity_rows_match_the_three_tables() {
    let s = sources();
    let tables: BTreeSet<String> = set(&s.extractors)
        .union(&set(&s.responses))
        .cloned()
        .chain(s.errors.iter().cloned())
        .collect();
    let rows = set(&s.rows);
    let missing_rows = only_in(&tables, &rows);
    let missing_tables = only_in(&rows, &tables);
    assert!(
        missing_rows.is_empty() && missing_tables.is_empty(),
        "ROWS of tests/doc_parity.rs and the Extractors, Responses and Errors tables of docs/guide/inference.md differ\n\
         in the tables, not in ROWS: {missing_rows:?}\n\
         in ROWS, in no table: {missing_tables:?}"
    );
}

#[test]
fn the_parsers_find_the_rows_that_exist_today() {
    let s = sources();
    assert_eq!(s.extractors.len(), 36, "extractors");
    assert_eq!(s.responses.len(), 43, "responses");
    assert_eq!(s.own_responses.len(), 21, "the crate's own responses");
    assert_eq!(s.errors.len(), 23, "errors");
    assert_eq!(s.wire.len(), 80, "distinct wire names");
    assert_eq!(s.rows.len(), 93, "ROWS entries");
}
