//! What Quire extracts from the valid corpus: the typed records keep their
//! fields, model tables, relationships, typed record keys, schedules and
//! timers as the documents author them.

mod support;

use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, extract, extract_semantic, fixtures, root, scratch, validate};

const BUNDLE: &str = "ix://agent-ix/spec-objects-business";
const ROLE: &str = "ix://agent-ix/spec-artifacts-process/ROLE";
const KERNEL_SCALARS: [&str; 9] = [
    "UUID",
    "Boolean",
    "Integer",
    "Decimal",
    "String",
    "Timestamp",
    "Duration",
    "Bytes",
    "JsonObject",
];

/// The object types that ship a template, and those with a SysML alternate.
const TYPES: [&str; 14] = [
    "domain",
    "entity",
    "value_object",
    "aggregate_root",
    "nested_entity",
    "repository",
    "event",
    "state_machine",
    "process",
    "enumeration",
    "population",
    "variant_set",
    "graph",
    "schedule",
];
const ALTERNATES: [&str; 3] = ["entity", "aggregate_root", "value_object"];

fn spec(document: &str) -> String {
    format!("business/spec/{document}")
}

fn source(document: &str) -> String {
    fs::read_to_string(fixtures().join("valid").join(spec(document))).expect("corpus document")
}

/// The semantic record of a valid corpus document, with no diagnostic.
fn record(document: &str) -> Value {
    clean(
        extract_semantic(&fixtures().join("valid"), &spec(document)),
        document,
    )
}

fn clean(semantic: Value, document: &str) -> Value {
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic
}

/// The data rows of the first table under `## <heading>`, read straight from
/// the Markdown: an oracle independent of the engine.
fn table_rows(text: &str, heading: &str) -> Vec<Vec<String>> {
    let mut lines = text
        .lines()
        .skip_while(|line| line.trim() != format!("## {heading}"));
    assert!(lines.next().is_some(), "no `## {heading}`");
    lines
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            line.trim()
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_string())
                .collect()
        })
        .collect()
}

fn multiplicity(text: &str) -> Value {
    let (lower, upper) = text.split_once("..").unwrap_or((text, text));
    let mut bound =
        json!({ "lower": lower.parse::<u64>().expect("lower"), "ordered": false, "unique": false });
    if upper != "*" {
        bound["upper"] = json!(upper.parse::<u64>().expect("upper"));
    }
    bound
}

/// The relations a `## Relationships` table declares, without source spans.
fn expected_relations(text: &str) -> Vec<Value> {
    table_rows(text, "Relationships")
        .into_iter()
        .map(|row| {
            let (category, composite) = match row[1].as_str() {
                "contains" | "aggregates" => ("structural", true),
                "emits" => ("dataflow", false),
                "persists" | "owns" => ("dependency", false),
                "references" => ("traceability", false),
                "schedules_process" | "anchored_on" => ("behavioral", false),
                "owned_by_role" | "accountable_to" => ("governance", false),
                verb => panic!("unexpected verb {verb}"),
            };
            let target = if row[2].starts_with("ix://") {
                row[2].clone()
            } else {
                format!("{BUNDLE}/{}", row[2])
            };
            let source = row.get(4).filter(|cell| !cell.is_empty());
            json!({
                "name": row[0],
                "verb": row[1],
                "category": category,
                "composite": composite,
                "target": target,
                "multiplicity": multiplicity(&row[3]),
                "sourceMultiplicity": multiplicity(source.map_or("0..*", String::as_str)),
            })
        })
        .collect()
}

fn without_spans(rows: &Value) -> Vec<Value> {
    rows.as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            let mut row = row.clone();
            row.as_object_mut().expect("row").remove("sourceSpan");
            row
        })
        .collect()
}

/// Every located relation equals its authored row, and its span is that row.
fn assert_located_rows(semantic: &Value, document: &str, text: &str) {
    assert_eq!(
        without_spans(&semantic["relations"]),
        expected_relations(text),
        "{document}"
    );
    let section = text
        .lines()
        .position(|line| line == "## Relationships")
        .unwrap_or(0);
    for row in semantic["relations"].as_array().into_iter().flatten() {
        let name = row["name"].as_str().expect("name");
        let (index, line) = text
            .lines()
            .enumerate()
            .skip(section)
            .find(|(_, line)| {
                line.starts_with('|')
                    && line
                        .trim_start_matches('|')
                        .trim()
                        .split('|')
                        .next()
                        .map(str::trim)
                        == Some(name)
            })
            .expect("row line");
        let span = &row["sourceSpan"];
        assert_eq!(
            span["path"],
            json!(format!("spec/{document}")),
            "{document}"
        );
        assert_eq!(span["startLine"], json!(index + 1), "{document} {name}");
        assert_eq!(span["startColumn"], json!(1), "{document} {name}");
        assert_eq!(span["endLine"], json!(index + 1), "{document} {name}");
        assert_eq!(
            span["endColumn"],
            json!(line.len() + 1),
            "{document} {name}"
        );
    }
}

fn names(values: &Value, key: &str) -> Vec<String> {
    values
        .as_array()
        .expect("array")
        .iter()
        .map(|value| value[key].as_str().expect(key).to_string())
        .collect()
}

/// Implements: FR-005-AC-3, FR-005-AC-4.
#[test]
fn every_template_extracts_clean_with_its_availability_and_bundle_targets() {
    let field_bearing = [
        "entity",
        "nested_entity",
        "value_object",
        "aggregate_root",
        "event",
        "state_machine",
        "process",
    ];
    for name in TYPES {
        let semantic = record(&format!("{name}.md"));
        let state = |kind: &str| semantic["availability"][kind]["state"].clone();
        let expect = |yes: bool| json!(if yes { "available" } else { "not_applicable" });
        assert_eq!(
            state("fields"),
            expect(field_bearing.contains(&name)),
            "{name}"
        );
        assert_eq!(
            state("clauses"),
            expect(field_bearing.contains(&name)),
            "{name}"
        );
        assert_eq!(
            state("operations"),
            expect(["repository", "state_machine"].contains(&name)),
            "{name}"
        );
        for field in semantic["fields"].as_array().into_iter().flatten() {
            let target = field["type"]["target"]["value"].as_str().expect("target");
            assert!(
                KERNEL_SCALARS.contains(&target) || target.starts_with(&format!("{BUNDLE}/type/")),
                "{name}: {target}"
            );
        }
    }
}

#[test]
#[trace("FR-005-AC-2", "FR-005-CON-2", "FR-007-AC-2")]
fn table_and_sysml_templates_extract_identical_fields_and_relationships() {
    let templates = root().join("spec_objects_business/templates");
    for name in ALTERNATES {
        let document = format!("{name}.md");
        let alternate = templates.join(format!("{name}.sysml.md"));
        let table = record(&document);
        let corpus = scratch(&format!("sysml-{name}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(&alternate, corpus.join(spec(&document))).expect("swap in the sysml template");
        let fence = clean(extract_semantic(&corpus, &spec(&document)), name);
        let _ = fs::remove_dir_all(&corpus);
        assert_eq!(table["fieldsForm"], json!("table"), "{name}");
        assert_eq!(fence["fieldsForm"], json!("fence"), "{name}");
        assert_eq!(table["fields"], fence["fields"], "{name}");
        if ["entity", "aggregate_root"].contains(&name) {
            let alternate_text = fs::read_to_string(&alternate).expect("sysml template");
            assert_eq!(
                fence["availability"]["relations"]["state"],
                json!("available"),
                "{name}"
            );
            assert_located_rows(&fence, &document, &alternate_text);
            assert_eq!(
                without_spans(&table["relations"]),
                without_spans(&fence["relations"]),
                "{name}"
            );
        }
        if name == "entity" {
            assert_eq!(names(&fence["relations"], "name"), ["orders"]);
            assert_eq!(fence["record"]["relations"], fence["relations"]);
        }
        if name == "aggregate_root" {
            let lines = table["fields"]
                .as_array()
                .expect("fields")
                .iter()
                .find(|field| field["name"] == "lines")
                .expect("lines");
            assert_eq!(
                lines["type"]["multiplicity"],
                json!({ "lower": 0, "ordered": false, "unique": false })
            );
        }
    }
}

/// Implements: FR-006-AC-2, FR-006-AC-6.
#[test]
fn every_model_table_extracts_row_for_row() {
    for (document, key, heading, column, entry) in [
        ("enumeration.md", "values", "Values", 0, "value"),
        ("state_machine.md", "states", "States", 0, "value"),
        (
            "state_machine.md",
            "transitions",
            "Transitions",
            2,
            "trigger",
        ),
        ("process.md", "steps", "Workflow", 0, "name"),
        ("process.md", "states", "States", 0, "value"),
        ("domain.md", "vocabulary", "Ubiquitous Language", 0, "term"),
    ] {
        let semantic = record(document);
        let rows = table_rows(&source(document), heading);
        assert!(!rows.is_empty(), "{document} {heading}");
        let expected: Vec<String> = rows.iter().map(|row| row[column].clone()).collect();
        assert_eq!(
            names(&semantic["record"][key], entry),
            expected,
            "{document} {key}"
        );
    }
    let machine = record("state_machine.md");
    let place = machine["record"]["transitions"]
        .as_array()
        .expect("transitions")
        .iter()
        .find(|t| t["trigger"] == "place")
        .expect("place");
    assert_eq!(
        (&place["from"], &place["to"], &place["emits"]),
        (
            &json!("Draft"),
            &json!("Placed"),
            &json!(format!("{BUNDLE}/event_001"))
        )
    );

    for (document, ids) in [
        (
            "population.md",
            vec!["aggregate_root_001", "entity_001", "process_001"],
        ),
        (
            "population-members.md",
            vec!["aggregate_root_001", "entity_001", "nested_entity_001"],
        ),
    ] {
        let semantic = record(document);
        let members: Vec<&Value> = semantic["model"]["population"]["members"]
            .as_array()
            .expect("members")
            .iter()
            .map(|member| &member["type"]["target"]["value"])
            .collect();
        let expected: Vec<Value> = ids
            .iter()
            .map(|id| json!(format!("{BUNDLE}/type/{id}")))
            .collect();
        assert_eq!(members, expected.iter().collect::<Vec<_>>(), "{document}");
    }
    assert_eq!(
        record("population-members.md")["record"],
        json!({ "extent": "open" })
    );
}

/// Implements: FR-006-AC-3.
#[test]
fn the_declared_model_fixture_extracts_every_mapping_feature() {
    let semantic = record("state_machine-declared-model.md");
    let model = &semantic["model"];
    assert_eq!(model["supertypes"][0]["target"], json!("state_machine_001"));
    let features: Vec<Value> = without_spans(&model["fieldFeatures"]);
    assert_eq!(
        features,
        vec![
            json!({ "field": "order_id", "presence": "required" }),
            json!({ "field": "returned_items", "subsets": ["items"] }),
            json!({ "field": "current_state", "presence": "required", "redefines": "current_state" }),
            json!({ "field": "reason", "presence": "optional" }),
            json!({ "field": "exchanged", "presence": "required" }),
        ]
    );
    let current = semantic["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|field| field["name"] == "current_state")
        .expect("current_state");
    assert_eq!(
        current["type"]["target"]["value"],
        json!(format!("{BUNDLE}/type/positive_003"))
    );
    let status = source("enumeration-return-status.md");
    let states = source("state_machine-declared-model.md");
    assert_eq!(
        table_rows(&status, "Values")
            .iter()
            .map(|r| &r[0])
            .collect::<Vec<_>>(),
        table_rows(&states, "States")
            .iter()
            .map(|r| &r[0])
            .collect::<Vec<_>>()
    );
    assert_eq!(
        without_spans(&model["operationFrames"]),
        vec![json!({
            "operation": "exchange",
            "pre": ["ReturnedItemsAreAtMostTheItems"],
            "post": ["ExchangedReturnHasReturnedItems"],
            "modifies": ["self.current_state", "self.returned_items", "self.exchanged"],
            "creates": ["Order"],
            "deletes": ["OrderLine"],
        })]
    );
    let transitions = &semantic["record"]["transitions"];
    assert_eq!(
        transitions[0]["guard"],
        json!({ "clauseId": "ReturnedItemsAreAtMostTheItems", "language": "filament" })
    );
    assert_eq!(
        transitions[0]["emits"],
        json!(format!("{BUNDLE}/event_001"))
    );
}

/// Implements: FR-006-AC-5.
#[test]
fn template_clauses_are_one_filament_fence_each() {
    for name in TYPES {
        let document = format!("{name}.md");
        let text = source(&document);
        let fences = text.lines().filter(|line| *line == "```filament").count();
        let clauses = record(&document)["clauses"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(clauses.len(), fences, "{document}");
        assert!(
            clauses.iter().all(|c| c["language"] == "filament"),
            "{document}"
        );
        assert!(!text.contains("```ocl"), "{document}");
    }
    assert!(
        source("state_machine.md")
            .lines()
            .any(|line| line.starts_with("Post: "))
    );
}

#[test]
#[trace(
    "FR-007-AC-2",
    "FR-007-AC-3",
    "FR-007-AC-5",
    "FR-007-AC-9",
    "FR-010-AC-5",
    "FR-010-AC-6"
)]
fn relationships_tables_lower_row_for_row_into_relations_and_typed_keys() {
    for document in [
        "aggregate_root.md",
        "aggregate_root-source-multiplicity.md",
        "domain.md",
        "entity.md",
        "entity-relationships.md",
        "entity-relationships-header-only.md",
        "repository.md",
        "process-emits.md",
        "repository-persists.md",
        "schedule.md",
        "schedule-elapsed-from-event.md",
    ] {
        let semantic = record(document);
        assert_eq!(semantic["formatVersion"], json!(2), "{document}");
        assert_eq!(
            semantic["availability"]["relations"]["state"],
            json!("available"),
            "{document}"
        );
        let text = source(document);
        assert_located_rows(&semantic, document, &text);
        match document {
            "entity.md" => assert_eq!(
                table_rows(&text, "Relationships"),
                [["orders", "references", "aggregate_root_001", "0..*"]]
            ),
            "repository.md" => assert_eq!(
                table_rows(&text, "Relationships"),
                [["orders", "persists", "aggregate_root_001", "0..*"]]
            ),
            _ => (),
        }
        let rows = semantic["relations"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let untyped: Vec<&Value> = rows
            .iter()
            .filter(|row| row["verb"] != "emits" && row["verb"] != "persists")
            .collect();
        let relations = semantic["record"]["relations"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(relations.iter().collect::<Vec<_>>(), untyped, "{document}");
        for (verb, key) in [("emits", "emits"), ("persists", "persists")] {
            let targets: Vec<&Value> = rows
                .iter()
                .filter(|row| row["verb"] == verb)
                .map(|row| &row["target"])
                .collect();
            if !targets.is_empty() {
                assert_eq!(
                    semantic["record"][key]
                        .as_array()
                        .expect(key)
                        .iter()
                        .collect::<Vec<_>>(),
                    targets,
                    "{document}"
                );
            }
        }
        if document.starts_with("aggregate_root") {
            let composite: Vec<&Value> =
                rows.iter().filter(|row| row["composite"] == true).collect();
            assert_eq!(
                semantic["record"]["members"]
                    .as_array()
                    .expect("members")
                    .iter()
                    .collect::<Vec<_>>(),
                composite,
                "{document}"
            );
            assert_eq!(names(&semantic["record"]["members"], "name"), ["lines"]);
            assert_eq!(
                semantic["record"]["emits"],
                json!([format!("{BUNDLE}/event_001")])
            );
        }
    }
    let navigation = record("aggregate_root-source-multiplicity.md");
    assert_eq!(
        navigation["relations"][0]["sourceMultiplicity"],
        multiplicity("1..1")
    );
    let verbs: Vec<String> = names(&record("entity-relationships.md")["relations"], "verb");
    assert_eq!(
        verbs,
        [
            "contains",
            "owns",
            "references",
            "references",
            "references",
            "accountable_to"
        ]
    );
    assert!(
        record("entity-relationships-header-only.md")["relations"]
            .as_array()
            .is_none_or(Vec::is_empty)
    );
    assert_eq!(
        table_rows(&source("domain.md"), "Relationships"),
        [
            ["orders", "contains", "aggregate_root_001", "0..*"],
            ["customers", "contains", "entity_001", "0..*"],
            ["order_lifecycle", "contains", "state_machine_001", "0..*"],
        ]
    );
}

#[test]
#[trace("FR-007-AC-2", "FR-007-AC-9")]
fn empty_process_relationships_table_differs_from_omission() {
    let document = "process.md";
    let semantic = record(document);
    assert_eq!(semantic["availability"]["relations"]["state"], "available");
    assert_eq!(semantic["relations"], json!([]));
    assert_eq!(semantic["record"]["emits"], json!([]));

    let text = source(document);
    let (without_table, _) = text
        .split_once("\n## Relationships\n")
        .expect("published process relationship table");
    let corpus = scratch("process-relationships-omitted");
    copy_tree(&fixtures().join("valid"), &corpus);
    fs::write(corpus.join(spec(document)), without_table).expect("omit the relationship table");
    let omitted = clean(extract_semantic(&corpus, &spec(document)), document);
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(
        omitted["availability"]["relations"]["state"],
        "not_applicable"
    );
    assert!(omitted.get("relations").is_none());
    assert!(omitted["record"].get("emits").is_none());
    assert_eq!(omitted["record"]["steps"], semantic["record"]["steps"]);
}

#[test]
#[trace("FR-007-AC-9")]
fn typed_relationships_refuse_existing_targets_of_the_wrong_kind() {
    for (document, verb, valid_target, wrong_target, wrong_kind) in [
        (
            "process-emits.md",
            "emits",
            "event_001",
            "aggregate_root_001",
            "aggregate_root",
        ),
        (
            "repository.md",
            "persists",
            "aggregate_root_001",
            "event_001",
            "event",
        ),
    ] {
        let text = source(document);
        let needle = format!("| {verb} | {valid_target} |");
        let line = text
            .lines()
            .position(|line| line.contains(&needle))
            .expect("positive relationship row")
            + 1;
        let mutated = text.replacen(&needle, &format!("| {verb} | {wrong_target} |"), 1);
        let corpus = scratch(&format!("{verb}-wrong-target-kind"));
        copy_tree(&fixtures().join("valid"), &corpus);
        let path = corpus.join(spec(document));
        fs::write(&path, mutated).expect("replace only the relationship target");
        let outcome = validate(&corpus);
        let _ = fs::remove_dir_all(&corpus);
        let locus = format!(
            "{}: line {line}: semantic.invalid-model-cell:",
            path.display()
        );
        let reason = format!(
            "target {wrong_target} (object type {wrong_kind}) satisfies no allowed_links token of `{verb}`"
        );
        assert!(
            outcome
                .lines
                .iter()
                .any(|finding| finding.contains(&locus) && finding.contains(&reason)),
            "{document} should report target-not-allowed at the authored row:\n{}",
            outcome.lines.join("\n")
        );
    }
}

#[test]
#[trace("FR-023-AC-1")]
fn event_occurrence_uses_the_tagged_timestamp_target() {
    let event = record("event-occurrence-timestamp.md");
    let fields = event["fields"].as_array().expect("event fields");
    let occurrence = fields
        .iter()
        .find(|field| field["name"] == "occurred_at")
        .expect("event occurrence field");
    assert_eq!(
        occurrence["type"]["target"],
        json!({ "kind": "KernelScalar", "value": "Timestamp" })
    );
    assert_eq!(occurrence["type"]["multiplicity"], multiplicity("0..1"));
}

/// Implements: FR-010-AC-3, FR-010-AC-8, FR-013-AC-2.
#[test]
fn record_sections_carry_the_event_source_state_binding_and_step_receiver() {
    assert_eq!(
        record("event.md")["record"]["source"],
        json!(format!("{BUNDLE}/aggregate_root_001"))
    );

    assert!(
        record("state_machine.md")["record"]
            .get("stateField")
            .is_none()
    );
    let bound = record("state_machine-state-field.md");
    assert_eq!(bound["record"]["stateField"], json!("current_state"));
    let text = source("state_machine-state-field.md");
    let line = |needle: &str| text.lines().position(|l| l == needle).expect(needle) + 1;
    let spans: Vec<&Value> = bound["recordSources"]
        .as_array()
        .expect("recordSources")
        .iter()
        .filter(|entry| entry["key"] == "stateField")
        .map(|entry| &entry["sourceSpan"])
        .collect();
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0]["startLine"], json!(line("## State Field")));
    assert_eq!(spans[0]["endLine"], json!(line("`current_state`")));

    let handoff = record("process-step-receiver.md");
    assert_eq!(handoff["record"]["steps"][0]["receiver"], json!(ROLE));
    assert!(
        handoff["recordRelations"]
            .as_array()
            .expect("recordRelations")
            .iter()
            .any(|relation| relation["validationPath"] == "/record/steps/0/receiver")
    );
    assert!(
        record("process-step-receiver-empty.md")["record"]["steps"][0]
            .get("receiver")
            .is_none()
    );
    assert!(
        record("process.md")["record"]["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .all(|step| step.get("receiver").is_none())
    );
}

/// Implements: FR-014-AC-4, FR-014-AC-6.
#[test]
fn schedules_and_timers_extract_their_typed_values() {
    let edges = |semantic: &Value| -> Vec<(String, String)> {
        semantic["relations"]
            .as_array()
            .expect("relations")
            .iter()
            .map(|r| {
                (
                    r["verb"].as_str().expect("verb").into(),
                    r["target"].as_str().expect("target").into(),
                )
            })
            .collect()
    };
    let process = format!("{BUNDLE}/process_001");
    let template = record("schedule.md");
    let mut values = template["record"].clone();
    values.as_object_mut().expect("record").remove("relations");
    assert_eq!(
        values,
        json!({
            "time_basis": "local-recurrence",
            "rrule": "FREQ=DAILY;BYHOUR=2;BYMINUTE=0",
            "time_zone": "Europe/Paris",
            "expected_output": "A sweep summary listing every stalled run and the action taken",
            "on_delay": "Run as soon as the window reopens and notify the owning role",
        })
    );
    assert_eq!(
        edges(&template),
        [
            ("schedules_process".into(), process.clone()),
            ("owned_by_role".into(), ROLE.into())
        ]
    );
    let elapsed = record("schedule-elapsed-from-event.md");
    assert_eq!(elapsed["record"]["time_basis"], json!("elapsed-from-event"));
    assert_eq!(elapsed["record"]["elapsed"], json!("PT4H"));
    assert_eq!(
        edges(&elapsed),
        [
            ("schedules_process".into(), process),
            ("owned_by_role".into(), ROLE.into()),
            ("anchored_on".into(), format!("{BUNDLE}/event_001")),
        ]
    );
    assert!(
        record("schedule-business-day-rule.md")["record"]
            .get("rrule")
            .is_none()
    );

    assert_eq!(
        record("process-timers.md")["record"]["timers"],
        json!([
            { "step": "open_window", "kind": "timeDate", "value": "2026-01-05T09:00:00Z" },
            { "step": "await_reply", "kind": "timeDuration", "value": "PT48H" },
            { "step": "sweep_queue", "kind": "timeCycle", "value": "R/2026-01-05T00:00:00Z/P1D" },
        ])
    );
    assert!(record("process.md")["record"].get("timers").is_none());
}

#[trace("FR-015-AC-1", "FR-015-AC-4", "FR-015-CON-1")]
#[test]
fn a_process_names_its_role_trigger_and_handoff_test() {
    let owned = record("process-owner.md");
    let edges: Vec<(&str, &str)> = owned["relations"]
        .as_array()
        .expect("relations")
        .iter()
        .filter_map(|r| Some((r["verb"].as_str()?, r["target"].as_str()?)))
        .collect();
    assert_eq!(edges, [("accountable_to", ROLE)]);
    let extracted = extract(&fixtures().join("valid"), &spec("process-owner.md"));
    let parts = &extracted["extraction"]["records"][0];
    assert_eq!(parts["trigger"], json!("A synthetic request arrives."));
    assert_eq!(
        parts["handoff_test"],
        json!("Someone new takes one synthetic request to its end using only this record.")
    );
}

#[test]
#[trace("FR-018-AC-1", "FR-018-AC-4", "FR-018-CON-1")]
fn an_entity_names_the_role_that_answers_for_it() {
    let owners = |document: &str| -> Vec<String> {
        record(document)["relations"]
            .as_array()
            .expect("relations")
            .iter()
            .filter(|relation| relation["verb"] == "accountable_to")
            .filter_map(|relation| relation["target"].as_str())
            .map(str::to_string)
            .collect()
    };
    assert_eq!(owners("entity-relationships.md"), [ROLE]);
    assert!(owners("entity.md").is_empty());
    let without = record("entity-without-relationships.md");
    assert!(without.get("relations").is_none(), "{without}");
}

#[test]
#[trace("FR-021-AC-1", "FR-021-AC-3")]
fn a_process_says_which_step_each_compensation_takes_back() {
    let taken_back = |document: &str| record(document)["record"]["compensations"].clone();
    assert_eq!(
        taken_back("process-compensations.md"),
        json!([
            { "step": "free_item", "undoes": "hold_item" },
            { "step": "cancel_all", "undoes": "hold_item" },
            { "step": "cancel_all", "undoes": "charge_account" },
        ])
    );
    assert_eq!(
        taken_back("process-steps-compensations.md"),
        json!([{ "step": "free_item", "undoes": "hold_item" }])
    );
    // The template has a compensation step and no table.
    assert_eq!(taken_back("process.md"), Value::Null);
}
