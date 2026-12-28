//! A field names the classes of the data it holds (FR-019).
//!
//! The `Carries` column needs a Quire release with quire-rs FR-075 CR-002, so
//! these tests are ignored until `tools/package.json` pins one. Run them with
//! `QUIRE=<path> cargo test --test field_links -- --ignored`.

mod support;

use std::fs;
use std::path::Path;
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

/// `text` with a `Carries` column whose cell is `cell` on row `row` of the
/// fields, counted from 0, and empty on the others.
fn with_column(text: &str, row: usize, cell: &str) -> String {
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
                0 => format!("{line} Carries |"),
                1 => format!("{line}---|"),
                n if n - 2 == row => format!("{line} {cell} |"),
                _ => format!("{line} |"),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

/// The valid corpus, two classes, and the `kind` document with a column.
fn corpus(name: &str, kind: &str, row: usize, cell: &str) -> std::path::PathBuf {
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
    fs::write(&path, with_column(&text, row, cell)).expect("write document");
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
#[ignore = "needs a Quire release with quire-rs FR-075 CR-002"]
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
#[ignore = "needs a Quire release with quire-rs FR-075 CR-002"]
#[trace("FR-019-AC-3", "FR-019-CON-2")]
fn a_cell_that_names_no_class_is_refused_at_its_row() {
    for (name, cell, classes, reason) in [
        (
            "no-class",
            "CLASS-404",
            true,
            "\"CLASS-404\" is not an artifact id",
        ),
        (
            "no-classification",
            "enumeration_001",
            true,
            "enumeration_001 (object type enumeration) satisfies no allowed_links token",
        ),
        (
            "no-module",
            "CLASS-001",
            false,
            "\"CLASS-001\" is not an artifact id",
        ),
    ] {
        let dir = corpus(name, "entity", 1, cell);
        if !classes {
            for id in ["CLASS-001", "CLASS-002"] {
                fs::remove_file(dir.join(format!("business/spec/{id}.md"))).expect("remove class");
            }
        }
        let path = dir.join("business/spec/entity.md");
        let text = fs::read_to_string(&path).expect("read entity");
        let line = 1 + text
            .lines()
            .position(|line| line.contains(&format!("| {cell} |")))
            .expect("changed row");
        let output = run(&dir, &["validate", "--okf", "--strict"], classes);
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
