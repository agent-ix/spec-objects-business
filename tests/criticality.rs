//! FR-024: a critical process needs a complete recovery plan that continues it.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, fixtures, module_args, quire, root, scratch, spec_members};

const CHECK: &str = "critical-process-without-workaround";
const DOCUMENT: &str = "business/spec/process-criticality.md";

/// Validate the valid corpus with the process at `criticality` and, beside it,
/// one runbook of each of `forms` that continues the process.
fn findings(name: &str, criticality: &str, forms: &[&str]) -> (bool, Vec<String>) {
    let corpus = scratch(name);
    copy_tree(&fixtures().join("valid"), &corpus);
    let process = corpus.join(DOCUMENT);
    let text = fs::read_to_string(&process).expect("process");
    assert!(text.contains("criticality: high\n"));
    fs::write(
        &process,
        text.replace(
            "criticality: high\n",
            &format!("criticality: {criticality}\n"),
        ),
    )
    .expect("write process");
    for form in forms {
        fs::write(
            corpus.join(format!("business/spec/{form}.md")),
            format!(
                "---\nid: RUN-{form}\ntitle: Synthetic plan\ntype: runbook\nobject: runbook\n\
                 plan_form: {form}\nrelationships:\n  - {{type: continues, target: \
                 \"ix://agent-ix/spec-objects-business/PROCESS-CRITICALITY-SYN-001\"}}\n---\n\
                 # Synthetic plan\n"
            ),
        )
        .expect("write runbook");
    }
    let output = Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(module_args())
        .arg("--module")
        .arg(root().join("tests/fixtures/modules/recovery-plan-stand-in"))
        .args(spec_members(&corpus))
        .output()
        .expect("run quire");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = fs::remove_dir_all(&corpus);
    let found = text
        .lines()
        .filter(|line| line.contains(CHECK))
        .map(str::to_owned)
        .collect();
    (output.status.success(), found)
}

#[test]
#[trace("FR-024-AC-1", "FR-024-AC-3")]
fn only_a_critical_process_needs_a_plan() {
    for criticality in ["low", "medium", "high"] {
        let (_, found) = findings(&format!("process-{criticality}"), criticality, &[]);
        assert!(found.is_empty(), "{criticality}: {found:?}");
    }
    let (passed, found) = findings("process-critical", "critical", &[]);
    assert!(!passed);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains(Path::new(DOCUMENT).file_name().unwrap().to_str().unwrap()),
        "{found:?}"
    );
}

#[test]
#[trace("FR-024-AC-3")]
fn a_complete_plan_counts_and_a_draft_does_not() {
    let (_, found) = findings("process-planned", "critical", &["recovery_plan"]);
    assert!(found.is_empty(), "{found:?}");
    let (passed, found) = findings("process-drafted", "critical", &["recovery_draft"]);
    assert!(!passed);
    assert_eq!(found.len(), 1, "{found:?}");
}
