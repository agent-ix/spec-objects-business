//! A field names the classes of the data it holds (FR-019).

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, fixtures, members, module_args, quire, scratch};

const TYPES: [&str; 5] = [
    "entity",
    "value_object",
    "aggregate_root",
    "nested_entity",
    "event",
];
const HEADER: &str = "| Field | Type | Multiplicity | Constraints |";
const CARRIES: &str = "Carries";
const PACKAGE: &str = "ix://agent-ix/spec-objects-business";

/// Run Quire over `corpus` with this module and, when `classes`, the module
/// that declares `data_classification`.
fn run(corpus: &Path, arguments: &[&str], classes: bool) -> Output {
    let mut command = Command::new(quire());
    command.args(arguments).args(module_args());
    if classes {
        command
            .arg("--module")
            .arg(fixtures().join("classification"));
    }
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    command.output().expect("run quire")
}

/// `text` with a column `header` whose cell is `cell` on row `row` of the
/// fields, counted from 0, and empty on the others.
fn with_column(text: &str, header: &str, row: usize, cell: &str) -> String {
    let start = text
        .lines()
        .position(|line| line.starts_with(HEADER))
        .expect("typed Properties table");
    let mut in_table = true;
    let lines: Vec<String> = text
        .lines()
        .enumerate()
        .map(|(index, line)| {
            in_table &= index < start || line.starts_with('|');
            if index < start || !in_table {
                return line.to_string();
            }
            match index - start {
                0 => format!("{line} {header} |"),
                1 => format!("{line}---|"),
                n if n - 2 == row => format!("{line} {cell} |"),
                _ => format!("{line} |"),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

/// The valid corpus, two classes, and the `kind` document with a `Carries`
/// column.
fn corpus(name: &str, kind: &str, row: usize, cell: &str) -> PathBuf {
    corpus_with(name, kind, CARRIES, row, cell)
}

/// [`corpus`] with a column of another verb.
fn corpus_with(name: &str, kind: &str, header: &str, row: usize, cell: &str) -> PathBuf {
    let dir = scratch(name);
    copy_tree(&fixtures().join("valid"), &dir);
    let spec = dir.join("business/spec");
    for id in ["CLASS-001", "CLASS-002"] {
        fs::write(
            spec.join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitle: \"Class {id}\"\ntype: data_classification\n\
                 object: data_classification\n---\n# [{id}] Class {id}\n"
            ),
        )
        .expect("write class");
    }
    let path = spec.join(format!("{kind}.md"));
    let text = fs::read_to_string(&path).expect("read document");
    fs::write(&path, with_column(&text, header, row, cell)).expect("write document");
    dir
}

fn extracted(corpus: &Path, kind: &str) -> Value {
    let document = corpus.join(format!("business/spec/{kind}.md"));
    let document = document.display().to_string();
    let arguments = [
        "--diagnostics-format",
        "json",
        "extract",
        &document,
        "--semantic",
    ];
    let output = run(corpus, &arguments, true);
    assert!(
        output.status.success(),
        "{kind}:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let all: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    all["semantic"].clone()
}

#[test]
#[trace("FR-019-AC-1", "FR-019-AC-2", "FR-019-CON-1")]
fn a_field_carries_its_classes_alone() {
    for kind in TYPES {
        let linked = corpus(kind, kind, 1, "CLASS-002, CLASS-001");
        let record = extracted(&linked, kind);
        let names: Vec<&str> = record["fields"]
            .as_array()
            .expect("fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect();
        let with_links: Vec<&Value> = record["model"]["fieldFeatures"]
            .as_array()
            .expect("field features")
            .iter()
            .filter(|feature| feature.get("links").is_some())
            .collect();
        assert_eq!(with_links.len(), 1, "{kind}: {with_links:?}");
        assert_eq!(with_links[0]["field"], names[1], "{kind}");
        assert_eq!(
            with_links[0]["links"],
            json!([{
                "verb": "carries",
                "targets": [format!("{PACKAGE}/CLASS-002"), format!("{PACKAGE}/CLASS-001")],
            }]),
            "{kind}"
        );

        // The declared record is that of the table without the column.
        let plain = extracted(&fixtures().join("valid"), kind);
        assert_eq!(record["fields"], plain["fields"], "{kind}");
        assert_eq!(record["record"], plain["record"], "{kind}");
        let _ = fs::remove_dir_all(&linked);
    }
}

#[test]
#[trace("FR-019-AC-3")]
fn a_cell_that_names_no_class_is_refused_at_its_row() {
    // An event also names the type of its payload.
    let payload = corpus("payload", "event", 1, "entity_001, CLASS-001");
    let record = extracted(&payload, "event");
    let features = record["model"]["fieldFeatures"].as_array();
    let links = features.and_then(|features| features.iter().find_map(|f| f.get("links")));
    assert_eq!(
        links.expect("links")[0]["targets"],
        json!([
            format!("{PACKAGE}/entity_001"),
            format!("{PACKAGE}/CLASS-001")
        ])
    );
    let _ = fs::remove_dir_all(&payload);

    for (name, cell, reason) in [
        (
            "no-class",
            "CLASS-404",
            "\"CLASS-404\" is not an artifact id",
        ),
        (
            "no-classification",
            "enumeration_001",
            "enumeration_001 (object type enumeration) satisfies no allowed_links token",
        ),
    ] {
        let dir = corpus(name, "entity", 1, cell);
        let path = dir.join("business/spec/entity.md");
        let text = fs::read_to_string(&path).expect("read entity");
        let line = 1 + text
            .lines()
            .position(|line| line.contains(&format!("| {cell} |")))
            .expect("changed row");
        let output = run(&dir, &["validate", "--okf", "--strict"], true);
        let findings = String::from_utf8_lossy(&output.stderr).into_owned()
            + &String::from_utf8_lossy(&output.stdout);
        let locus = format!("{}: line {line}: semantic.", path.display());
        assert!(!output.status.success(), "{name}");
        assert!(
            findings
                .lines()
                .any(|finding| finding.contains(&locus) && finding.contains(reason)),
            "{name}: expected {reason:?} at line {line}\n{findings}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
#[trace("FR-019-CON-2")]
fn without_its_module_the_class_is_reported_and_the_field_is_not() {
    let dir = corpus("no-module", "entity", 1, "CLASS-001");
    let output = run(&dir, &["validate", "--okf", "--strict"], false);
    let findings = String::from_utf8_lossy(&output.stderr).into_owned()
        + &String::from_utf8_lossy(&output.stdout);
    let about = |file: &str| {
        let path = dir.join("business/spec").join(file).display().to_string();
        findings
            .lines()
            .filter(|finding| finding.contains(&path))
            .collect::<Vec<_>>()
    };
    assert!(
        about("CLASS-001.md")
            .iter()
            .any(|finding| finding.contains("unknown type 'data_classification'")),
        "{findings}"
    );
    let field: Vec<_> = about("entity.md")
        .into_iter()
        .filter(|finding| finding.contains("CLASS-001") || finding.contains("semantic."))
        .collect();
    assert!(field.is_empty(), "{field:#?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
#[trace("FR-019-AC-4")]
fn a_field_names_a_role_beside_the_role_of_its_entity() {
    let kind = "entity-relationships";
    let row = fs::read_to_string(fixtures().join(format!("valid/business/spec/{kind}.md")))
        .expect("read entity")
        .lines()
        .find(|line| line.contains("| accountable_to |"))
        .expect("accountable_to row")
        .to_string();
    let role = row.split('|').nth(3).expect("target").trim();
    let dir = corpus_with("role", kind, "Accountable To", 1, role);
    let record = extracted(&dir, kind);
    let features = record["model"]["fieldFeatures"]
        .as_array()
        .expect("field features");
    let links: Vec<&Value> = features.iter().filter_map(|f| f.get("links")).collect();
    assert_eq!(
        links,
        [&json!([{ "verb": "accountable_to", "targets": [role] }])]
    );
    let rows = record["relations"].as_array().expect("relations");
    let owners = rows.iter().filter(|row| row["verb"] == "accountable_to");
    assert_eq!(owners.count(), 1, "{rows:?}");
    let _ = fs::remove_dir_all(&dir);
}
