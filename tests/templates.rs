//! The shipped templates are valid documents of this module.
//!
//! - Each exported object type ships `templates/<type>.md`, and the valid
//!   corpus holds it byte for byte, so the strict corpus run validates it.
//! - Each `templates/<type>.sysml.md` (the same declarations as one `sysml`
//!   fence) validates under `--strict` in place of its table form.

mod support;

use std::fs;

use support::{copy_tree, corpus_findings, fixtures, root, scratch, validate};

fn templates() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join("spec_objects_business/templates"))
        .expect("templates/")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The `semantic.exports` list of the manifest.
fn exports() -> Vec<String> {
    let manifest =
        fs::read_to_string(root().join("spec_objects_business/manifest.yaml")).expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != "exports:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start()[2..].trim().to_string())
        .collect()
}

/// Implements: FR-005-AC-1.
#[test]
fn every_exported_type_ships_a_template_the_valid_corpus_holds_unchanged() {
    let tables: Vec<String> = templates()
        .into_iter()
        .filter(|name| !name.ends_with(".sysml.md"))
        .collect();
    let mut expected: Vec<String> = exports().iter().map(|t| format!("{t}.md")).collect();
    expected.sort();
    assert_eq!(tables, expected);
    for name in tables {
        let shipped =
            fs::read(root().join("spec_objects_business/templates").join(&name)).expect("template");
        let corpus = fs::read(fixtures().join("valid/business/spec").join(&name))
            .unwrap_or_else(|e| panic!("valid/business/spec/{name}: {e}"));
        assert!(
            shipped == corpus,
            "valid/business/spec/{name} differs from the template"
        );
    }
}

/// Implements: FR-005-AC-2.
#[test]
fn each_sysml_template_validates_in_place_of_its_table_form() {
    let mut failures = Vec::new();
    for name in templates() {
        let Some(stem) = name.strip_suffix(".sysml.md") else {
            continue;
        };
        let corpus = scratch(&format!("template-{stem}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            root().join("spec_objects_business/templates").join(&name),
            corpus.join("business/spec").join(format!("{stem}.md")),
        )
        .expect("swap in the sysml template");
        let findings = corpus_findings(&validate(&corpus).lines, &corpus);
        if !findings.is_empty() {
            failures.push(format!("{name}:\n  {}", findings.join("\n  ")));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
