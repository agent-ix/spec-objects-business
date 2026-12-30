//! The module's declared `depends_on`: the manifest lists it, and Quire
//! loading the module with only those dependencies resolves what it needs.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use support::{quire, root, scratch};

const DEPENDS_ON: &str = "depends_on:\n\
- name: spec-artifacts-iso\n  version_range: ^0.3.0\n\
- name: spec-artifacts-process\n  version_range: ^0.3.0\n\
semantic:\n";

/// Link targets declared by a module that this one does not depend on.
const CO_INSTALLED: [&str; 6] = [
    "action",
    "data_classification",
    "data_pipeline",
    "data_schema",
    "governed_asset",
    "system_connection",
];

#[test]
#[trace("FR-003-AC-7", "FR-015-CON-2", "FR-017-AC-2", "FR-020-CON-1")]
fn the_declared_dependencies_load_the_module() {
    let module = root().join("spec_objects_business");
    let manifest = fs::read_to_string(module.join("manifest.yaml")).expect("manifest.yaml");

    let repo = scratch("depends-on");
    fs::create_dir_all(repo.join("spec")).expect("create spec");
    let installed = env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    );
    // Only this module is named, so Quire loads what `depends_on` and the
    // semantic imports name from the module path and nothing else.
    let output = Command::new(quire())
        .args(["relations", "--module"])
        .arg(&module)
        .arg("--scope")
        .arg(&repo)
        .env("IX_FILAMENT_MODULES_PATH", installed)
        .env_remove("IX_SCHEMA_PATH")
        .env("HOME", &repo)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}");

    let own: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("module 'spec-objects-business' "))
        .collect();
    let edges: Vec<&&str> = own
        .iter()
        .filter(|line| line.starts_with("UnknownEdgeType"))
        .collect();
    assert!(edges.is_empty(), "unknown edge types: {edges:#?}");
    let unresolved: BTreeSet<&str> = own
        .iter()
        .filter(|line| line.starts_with("UnknownRole"))
        .filter_map(|line| line.split("references role '").nth(1)?.split('\'').next())
        .collect();
    assert_eq!(unresolved, BTreeSet::from(CO_INSTALLED), "{own:#?}");

    assert!(
        manifest.contains(DEPENDS_ON),
        "depends_on is not the two declared modules"
    );
}

/// The one type of this module that another module's risk, control or incident
/// can name through the `assessable` role.
#[test]
#[trace("FR-017-AC-1")]
fn only_a_process_can_be_assessed() {
    let manifest = fs::read_to_string(root().join("spec_objects_business/manifest.yaml"))
        .expect("manifest.yaml");
    assert!(
        manifest.contains("\n  assessable: { description: "),
        "the role"
    );
    let carriers: Vec<&str> = manifest
        .split("\n- name: ")
        .skip(1)
        .filter(|entry| {
            entry
                .lines()
                .any(|line| line.starts_with("  roles: ") && line.contains("assessable"))
        })
        .filter_map(|entry| entry.lines().next())
        .collect();
    assert_eq!(carriers, ["process"]);
}
