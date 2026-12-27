//! The inputs of the native declaration packages: the samples that
//! `native/declarations.json` names, the manual workflow, and, on request, the
//! packing tool itself (`cargo test --test native -- --ignored`, after
//! `make native-setup`).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use serde_yaml_ng::Value as Yaml;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn text(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn json(path: &str) -> Value {
    serde_json::from_str(&text(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn yaml(path: &str) -> Yaml {
    serde_yaml_ng::from_str(&text(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Run a `make` target as a shell would. Cargo sets these two for this test,
/// and they would replace the toolchain that the compiler checkout pins.
fn make(target: &str) {
    let status = Command::new("make")
        .arg(target)
        .env_remove("CARGO")
        .env_remove("RUSTUP_TOOLCHAIN")
        .current_dir(root())
        .status()
        .expect("make");
    assert!(status.success(), "make {target}");
}

#[trace("TC-135", "FR-016-AC-1")]
#[test]
fn every_object_type_has_one_sample_record() {
    let manifest = yaml("spec_objects_business/manifest.yaml");
    let declared: BTreeSet<&str> = manifest["object_types"]
        .as_sequence()
        .expect("object_types")
        .iter()
        .map(|entry| entry["name"].as_str().expect("name"))
        .collect();
    let inputs = json("native/declarations.json");
    let samples = inputs["samples"]["object_types"]
        .as_object()
        .expect("object_types samples");
    assert_eq!(
        samples.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        declared
    );
    for (name, sample) in samples {
        let reference = sample["record"].as_str().expect("record reference");
        let (file, pointer) = reference.split_once('#').expect("a pointer");
        assert!(
            json(file).pointer(pointer).is_some_and(Value::is_object),
            "{name}: {reference}"
        );
    }
}

#[trace("TC-138", "FR-016-AC-4")]
#[test]
fn the_native_workflow_defaults_to_reviewed_promotion_and_keeps_linux_build_only() {
    let workflow = yaml(".github/workflows/release-native.yml");
    let triggers: Vec<&str> = workflow["on"]
        .as_mapping()
        .expect("triggers")
        .keys()
        .filter_map(Yaml::as_str)
        .collect();
    assert_eq!(triggers, ["workflow_dispatch"]);
    let pinned = text("Makefile")
        .lines()
        .find_map(|line| line.strip_prefix("FCD_REV := ").map(str::to_owned))
        .expect("FCD_REV");
    assert_eq!(
        workflow["jobs"]["build-only"]["with"]["fcd_revision"].as_str(),
        Some(pinned.as_str())
    );
    assert_eq!(
        workflow["on"]["workflow_dispatch"]["inputs"]["operation"]["default"],
        "promote-draft"
    );
    assert_eq!(
        workflow["on"]["workflow_dispatch"]["inputs"]["native_release_sha256"]["required"],
        false
    );
    assert_eq!(
        workflow["jobs"]["build-only"]["if"].as_str(),
        Some("${{ inputs.operation == 'build-only' }}")
    );
}

#[trace("TC-140", "FR-016-AC-4", "FR-016-AC-5")]
#[test]
fn the_native_workflow_inspects_the_matching_draft_before_its_write_step() {
    let workflow = yaml(".github/workflows/release-native.yml");
    let promotion = &workflow["jobs"]["promote-draft"];
    let condition = promotion["if"].as_str().expect("promotion condition");
    assert!(condition.contains("inputs.operation == 'promote-draft'"));
    assert!(condition.contains("github.ref_type == 'tag'"));
    assert!(condition.contains("github.ref_name == format('v{0}', inputs.version)"));
    assert_eq!(promotion["permissions"]["contents"], "write");

    let verifier = promotion["env"]["VERIFIER_REVISION"]
        .as_str()
        .expect("verifier revision");
    assert_eq!(verifier, "88b369e8ccfeda2c8f16a0c15f6fe58526685e0e");

    let steps = promotion["steps"].as_sequence().expect("promotion steps");
    let digest = steps
        .iter()
        .position(|step| step["name"] == "Require the reviewed manifest digest")
        .expect("manifest digest gate");
    let inspector = steps
        .iter()
        .position(|step| step["name"] == "Inspect the reviewed native asset inventory")
        .expect("inspector step");
    let publish = steps
        .iter()
        .position(|step| step["name"] == "Publish the verified draft release")
        .expect("publish step");
    assert!(digest < inspector, "digest gate must precede inspection");
    assert!(inspector < publish, "inspection must precede promotion");
    assert_eq!(
        steps[digest]["run"].as_str(),
        Some("test -n \"$NATIVE_RELEASE_SHA256\"")
    );
    let inspect_command = steps[inspector]["run"].as_str().expect("inspect command");
    for argument in [
        "inspect-publication",
        "--manifest-sha256",
        "--module agent-ix/spec-objects-business",
        "--release-version",
        "--module-commit",
        "--compiler-commit 1dcb5e827020a8525c0f5265e1ec0477f170d0e1",
    ] {
        assert!(inspect_command.contains(argument), "missing {argument}");
    }
    assert_eq!(
        steps[inspector]["env"]["NATIVE_RELEASE_SHA256"],
        "${{ inputs.native_release_sha256 }}"
    );
    let write_jobs: Vec<&str> = workflow["jobs"]
        .as_mapping()
        .expect("workflow jobs")
        .iter()
        .filter_map(|(name, job)| {
            (job["permissions"]["contents"] == "write")
                .then(|| name.as_str())
                .flatten()
        })
        .collect();
    assert_eq!(write_jobs, ["promote-draft"]);
    assert!(
        steps[publish]["run"]
            .as_str()
            .expect("publish command")
            .contains("gh release edit")
    );
}

#[trace("TC-136", "FR-016-AC-2")]
#[test]
#[ignore = "builds the compiler from filament-core-data"]
fn the_declarations_lower_and_accept_their_samples() {
    make("native-lower");
}

#[trace("TC-137", "FR-016-AC-3")]
#[test]
#[ignore = "needs make native-setup and packs every language"]
fn a_local_bundle_builds_and_verifies() {
    make("native");
    let names: Vec<String> = fs::read_dir(root().join("dist/native"))
        .expect("bundle")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names.len(), 5, "{names:?}");
    let declarations = json("native/declarations.json");
    let codec = declarations["codec"]["path"]
        .as_str()
        .expect("pinned codec path");
    assert!(names.iter().any(|name| name == codec), "{codec}: {names:?}");
    assert_eq!(
        names.iter().filter(|name| name.ends_with(".whl")).count(),
        2
    );
    for suffix in [".crate", ".tgz", "native-release.json"] {
        assert!(
            names.iter().any(|name| name.ends_with(suffix)),
            "{suffix}: {names:?}"
        );
    }
}
