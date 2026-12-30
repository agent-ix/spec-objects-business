//! Links to and from types of other modules, and domains that own their
//! records. The module under `tests/fixtures/modules` stands in for those
//! modules; `tests/fixtures/linked` holds the documents, laid over the valid
//! corpus.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    copy_tree, corpus_findings, fixtures, members, module_args, quire, scratch, validated,
};

const BUNDLE: &str = "agent-ix/spec-objects-business";
const OTHERS: &str = "agent-ix/spec-objects-business-test-links";

/// Run Quire over `corpus` with this module and the stand-in module. The
/// governance module declares a `governed_asset` too, and the enterprise module
/// needs the governance module, so both are left out.
fn run(corpus: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(quire());
    command.args(arguments).args(upstream());
    command
        .arg("--module")
        .arg(fixtures().join("modules/spec-objects-business-test-links"));
    for (repo, dir) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    command.output().expect("run quire")
}

/// The installed modules, without the governance module, whose types the
/// stand-in declares, and the enterprise module, which depends on it.
fn upstream() -> Vec<String> {
    module_args()
        .chunks(2)
        .filter(|pair| {
            !pair[1].ends_with("/spec-objects-governance")
                && !pair[1].ends_with("/spec-objects-enterprise")
        })
        .flatten()
        .cloned()
        .collect()
}

/// The valid corpus and the linked documents, with `edits` of
/// `(document, from, to)` made in them.
fn corpus(name: &str, edits: &[(&str, &str, &str)]) -> PathBuf {
    let dir = scratch(name);
    copy_tree(&fixtures().join("valid"), &dir);
    copy_tree(&fixtures().join("linked"), &dir);
    for (document, from, to) in edits {
        let path = dir.join(format!("business/spec/{document}.md"));
        let text = fs::read_to_string(&path).expect("linked document");
        assert!(text.contains(from), "{document} holds no {from}");
        fs::write(&path, text.replacen(from, to, 1)).expect("edit document");
    }
    dir
}

fn findings(name: &str, edits: &[(&str, &str, &str)]) -> Vec<String> {
    let dir = corpus(name, edits);
    let output = run(&dir, &["validate", "--okf", "--strict"]);
    let found = corpus_findings(&validated(&output), &dir);
    let _ = fs::remove_dir_all(&dir);
    found
}

fn semantic(corpus: &Path, document: &str) -> Value {
    let path = corpus.join(format!("business/spec/{document}.md"));
    let path = path.display().to_string();
    let output = run(
        corpus,
        &[
            "--diagnostics-format",
            "json",
            "extract",
            &path,
            "--semantic",
        ],
    );
    assert!(
        output.status.success(),
        "{document}:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let all: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    all["semantic"].clone()
}

fn id(name: &str) -> String {
    format!("ix://{BUNDLE}/{name}")
}

/// Every linked document is valid: a process with the systems, the pipeline
/// and the connection it uses, one whose steps name them, a risk about a
/// process, and a domain that owns two types of another module.
#[trace("FR-017-AC-3", "FR-020-AC-1", "FR-020-AC-3", "FR-022-AC-1")]
#[test]
fn the_linked_records_validate() {
    assert_eq!(findings("linked", &[]), [""; 0]);
}

#[trace("FR-017-AC-3")]
#[test]
fn a_risk_cannot_name_a_domain() {
    let edits = [("RISK-BILLING", "PROC-BILLING", "DOM-BILLING")];
    let found = findings("risk-about-a-domain", &edits);
    assert!(
        found
            .iter()
            .any(|line| line.contains("RISK-BILLING.md")
                && line.contains("[disallowed-edge-target]")),
        "{found:?}"
    );
}

#[trace("FR-020-AC-2", "FR-020-AC-4")]
#[test]
fn a_process_and_a_step_use_no_record_outside_the_list() {
    for (name, edit, reason) in [
        (
            "uses-invoice",
            ("PROC-BILLING", "| SYS-LEDGER |", "| INV-1 |"),
            "target INV-1 (object type invoice) satisfies no allowed_links token of `uses`",
        ),
        (
            "step-uses-invoice",
            ("PROC-CREDIT", "| | PIPE-INVOICES |", "| | INV-1 |"),
            "target `INV-1` is not an allowed target kind for `uses`",
        ),
        (
            "step-uses-two",
            (
                "PROC-CREDIT",
                "| | PIPE-INVOICES |",
                "| | PIPE-INVOICES, SYS-LEDGER |",
            ),
            "target `PIPE-INVOICES, SYS-LEDGER` is not a resolvable artifact identity",
        ),
    ] {
        // One more record, of a type that no process uses.
        let invoice = (
            "SYS-LEDGER",
            "id: SYS-LEDGER\ntitle: \"Ledger\"\ntype: governed_asset\nobject: governed_asset",
            "id: INV-1\ntitle: \"Invoice\"\ntype: invoice\nobject: invoice",
        );
        let edits: &[_] = if edit.2.contains("INV-1") {
            &[edit, invoice]
        } else {
            &[edit]
        };
        let found = findings(name, edits);
        assert!(
            found
                .iter()
                .any(|line| line.contains(edit.0) && line.contains(reason)),
            "{name}: {found:#?}"
        );
    }
}

#[trace("FR-020-AC-3")]
#[test]
fn extraction_returns_what_each_step_uses() {
    let dir = corpus("step-uses", &[]);
    let record = semantic(&dir, "PROC-CREDIT");
    let steps = record["record"]["steps"].as_array().expect("steps");
    let used: Vec<Option<&str>> = steps.iter().map(|step| step["uses"].as_str()).collect();
    let [system, pipeline, connection] = ["SYS-BILLING", "PIPE-INVOICES", "CON-LEDGER"].map(id);
    assert_eq!(
        used,
        [
            Some(system.as_str()),
            Some(pipeline.as_str()),
            Some(connection.as_str()),
            None
        ]
    );
    let located: Vec<(&str, &str)> = record["recordRelations"]
        .as_array()
        .expect("recordRelations")
        .iter()
        .filter(|relation| relation["verb"] == "uses")
        .filter_map(|r| Some((r["validationPath"].as_str()?, r["target"].as_str()?)))
        .collect();
    assert_eq!(
        located,
        [
            ("/record/steps/0/uses", system.as_str()),
            ("/record/steps/1/uses", pipeline.as_str()),
            ("/record/steps/2/uses", connection.as_str()),
        ]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[trace("FR-022-AC-1", "FR-022-AC-2")]
#[test]
fn a_population_lists_types_that_another_module_declares() {
    let dir = corpus("module-types", &[]);
    let model = semantic(&dir, "POP-BILLING")["model"]["population"].clone();
    let types: Vec<&Value> = model["members"]
        .as_array()
        .expect("members")
        .iter()
        .map(|member| &member["type"]["target"]["value"])
        .collect();
    assert_eq!(
        types,
        [
            &json!(format!("ix://{OTHERS}/type/customer_account")),
            &json!(format!("ix://{OTHERS}/type/invoice")),
        ]
    );
    let _ = fs::remove_dir_all(&dir);

    let found = findings(
        "module-type-unknown",
        &[("POP-BILLING", "| invoice |", "| test_risk |")],
    );
    assert!(
        found.iter().any(
            |line| line.contains("POP-BILLING.md") && line.contains("semantic.unresolved-type")
        ),
        "{found:#?}"
    );
}

fn git(dir: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=Fixture", "-c", "user.email=f@example.org"])
        .args(["-c", "commit.gpgsign=false"])
        .args(arguments)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// The records from which a `verb` link leads to `target`, by a Quire path
/// query against the arrows of the links.
fn linked_from(dir: &Path, verb: &str, target: &str, from: (&str, &str)) -> Vec<String> {
    let scope: Vec<Value> = members()
        .iter()
        .map(|(repo, part)| {
            let revision = git(&dir.join(part), &["rev-parse", "HEAD"]);
            json!({ "repo": repo, "revision": revision, "coverage": "complete" })
        })
        .collect();
    let request = json!({
        "schema": "quire.path-query/v1",
        "policy": { "id": "linked-records", "version": "1" },
        "members": scope,
        "scope": "example",
        "as_of": "2026-12-30T00:00:00Z",
        "seeds": [id(target)],
        "steps": [{
            "name": verb, "family": format!("{OTHERS}:{verb}"), "direction": "reverse",
            "from_types": [from.1], "to_types": [from.0],
            "repeat": { "min": 1, "max": 1 }, "where": [],
        }],
        "limits": { "max_depth": 1, "max_paths": 10, "max_work": 1000 },
    });
    let file = dir.join("query.json");
    fs::write(&file, request.to_string()).expect("write query");
    let file = file.display().to_string();
    let query = ["relations", "--json", "--path-query", &file];
    let output = run(dir, &query);
    let report: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&output.stderr)));
    report["paths"]
        .as_array()
        .unwrap_or_else(|| panic!("{report}"))
        .iter()
        .map(|path| path["hops"][0]["reached"].as_str().expect("reached").into())
        .collect()
}

#[trace("FR-020-AC-5", "FR-022-AC-3")]
#[test]
fn a_system_leads_to_its_processes_and_a_population_to_its_owner() {
    let dir = corpus("queries", &[]);
    for (_, part) in members() {
        for arguments in [
            &["init", "-q"][..],
            &["add", "spec"],
            &["commit", "-q", "-m", "Fixture"],
        ] {
            git(&dir.join(&part), arguments);
        }
    }
    let used_by = |target, kind| linked_from(&dir, "uses", target, ("process", kind));
    assert_eq!(
        used_by("SYS-BILLING", "governed_asset"),
        [id("PROC-BILLING"), id("PROC-CREDIT")]
    );
    assert_eq!(
        used_by("PIPE-INVOICES", "data_pipeline"),
        [id("PROC-BILLING")]
    );
    assert_eq!(
        linked_from(&dir, "contains", "POP-BILLING", ("domain", "population")),
        [id("DOM-BILLING")]
    );
    assert_eq!(
        linked_from(
            &dir,
            "holds",
            "POP-BILLING",
            ("governed_asset", "population")
        ),
        [id("SYS-BILLING")]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[trace("FR-022-AC-4")]
#[test]
fn a_type_of_another_module_has_one_owner() {
    let two_owners = |found: &[String]| {
        found
            .iter()
            .filter(|line| line.contains("[type-in-two-domains]"))
            .cloned()
            .collect::<Vec<_>>()
    };
    let population = "| records | contains | POP-BILLING | 0..* |\n";
    let second = format!("{population}| more | contains | population_001 | 0..* |\n");
    let repeated = "| Order |\n| Customer |\n| invoice |\n";
    let row = "| Order |\n| Customer |\n";

    // One domain lists the type in two populations.
    let one = findings(
        "one-owner",
        &[
            ("DOM-BILLING", population, &second),
            ("population", row, repeated),
        ],
    );
    assert_eq!(two_owners(&one), [""; 0]);

    // Another domain lists it.
    let orders = "| customers | contains | entity_001 | 0..* |\n";
    let owned = format!("{orders}| records | contains | population_001 | 0..* |\n");
    let two = findings(
        "two-owners",
        &[("domain", orders, &owned), ("population", row, repeated)],
    );
    let found = two_owners(&two);
    assert_eq!(found.len(), 1, "{two:#?}");
    for name in [
        "'invoice'",
        "'DOM-BILLING' (in 'POP-BILLING')",
        "'domain_001' (in 'population_001')",
    ] {
        assert!(found[0].contains(name), "{name}: {found:?}");
    }
}
