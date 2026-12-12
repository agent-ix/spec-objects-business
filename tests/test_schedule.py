"""Schedule object type and process timers (FR-014, PLAT-2209).

A `schedule` states timing intent for one process: its time basis, recurrence
or elapsed duration, expected output and delay handling, plus who owns it.
Whether a run happened stays in the tool that ran it. A `process` may add an
optional `## Timers` table of BPMN timer definitions.

The schema rows are hand-built records against the shipped schemas (schema
evidence). The engine rows validate and extract the skeleton and the positive
fixtures; the negative fixtures are refused by the TC-054 sweep.
"""

from __future__ import annotations

import pytest

from tests.conftest import (
    BUNDLE_PACKAGE,
    PACKAGE_ROOT,
    POSITIVE_DIR,
    SKELETONS_DIR,
    frontmatter,
    load_manifest,
    locators,
    object_type,
    semantic_target_value,
)
from tests.test_role_schemas import field

SCHEDULE_SKELETON = SKELETONS_DIR / "schedule.md"
ELAPSED_FIXTURE = POSITIVE_DIR / "schedule-elapsed-from-event.md"
TIMERS_FIXTURE = POSITIVE_DIR / "process-timers.md"

ROLE_TARGET = "ix://agent-ix/spec-artifacts-process/ROLE"
PROCESS_TARGET = f"ix://{BUNDLE_PACKAGE}/process_001"
EVENT_TARGET = f"ix://{BUNDLE_PACKAGE}/event_001"

SCHEDULE_EDGES = {
    "schedules_process": ("behavioral", ["process"]),
    "owned_by_role": ("governance", ["RoleSpec"]),
    "anchored_on": ("behavioral", ["event"]),
}

SCHEDULE_SECTIONS = {
    "time_basis": ("Time Basis", True),
    "rrule": ("RRule", False),
    "time_zone": ("Time Zone", False),
    "elapsed": ("Elapsed", False),
    "expected_output": ("Expected Output", True),
    "on_delay": ("On Delay", True),
}


def relation(verb: str, target: str) -> dict:
    return {
        "verb": verb,
        "category": SCHEDULE_EDGES[verb][0],
        "target": target,
    }


PROCESS_EDGE = relation("schedules_process", PROCESS_TARGET)
OWNER_EDGE = relation("owned_by_role", ROLE_TARGET)
ANCHOR_EDGE = relation("anchored_on", EVENT_TARGET)

LOCAL = {
    "time_basis": "local-recurrence",
    "rrule": "FREQ=DAILY;BYHOUR=2;BYMINUTE=0",
    "time_zone": "Europe/Paris",
    "expected_output": "A sweep summary",
    "on_delay": "Run when the window reopens",
    "relations": [PROCESS_EDGE, OWNER_EDGE],
}

ELAPSED = {
    "time_basis": "elapsed-from-event",
    "elapsed": "PT4H",
    "expected_output": "A follow-up record",
    "on_delay": "Escalate to the owning role",
    "relations": [PROCESS_EDGE, OWNER_EDGE, ANCHOR_EDGE],
}

IDENTITY = field("run_id", "UUID", identity=True)

TIMERS = [
    {"step": "open_window", "kind": "timeDate", "value": "2026-01-05T09:00:00Z"},
    {"step": "await_reply", "kind": "timeDuration", "value": "PT48H"},
    {"step": "sweep_queue", "kind": "timeCycle", "value": "R/2026-01-05T00:00:00Z/P1D"},
]


@pytest.fixture(scope="module")
def schedule(schema_registry):
    return schema_registry("Schedule")


@pytest.fixture(scope="module")
def process(schema_registry):
    return schema_registry("Process")


@pytest.fixture(scope="module")
def schedule_bundle(bundle_index):
    """The skeleton bundle index plus the imported `RoleSpec` the schedule
    skeleton and fixture name as their owner."""
    return {
        **bundle_index,
        "imports": {"agent-ix/spec-artifacts-process": ["RoleSpec"]},
        "importedArtifacts": [
            {
                "package": "agent-ix/spec-artifacts-process",
                "id": "ROLE",
                "object": "RoleSpec",
            }
        ],
    }


@pytest.fixture(scope="module")
def extract_document(quire_engine, semantic_module, schedule_bundle):
    """Extract one document under the schedule bundle with its object type's
    data schema and relation vocabulary, as the relationships tests do."""
    # Imported here: tests.test_relationships reads the quire version on import.
    from tests.test_relationships import data_schema, relation_vocabulary

    def extract(path):
        text = path.read_text()
        front = frontmatter(text)
        return quire_engine.extract_semantic(
            {
                "markdown": text,
                "module": semantic_module,
                "path": str(path),
                "sourceIdentity": f"ix://{BUNDLE_PACKAGE}/{front['id']}",
                "bodyExtraction": object_type(front["object"])["body_extraction"],
                "dataSchema": data_schema(front["object"]),
                "bundle": schedule_bundle,
                "relationVocabulary": relation_vocabulary(front["object"]),
            }
        )

    return extract


def edges(record: dict) -> list[tuple[str, str]]:
    """The `(verb, target)` of each extracted relation, in row order."""
    relations = record.get("relations") or record.get("record", {}).get("relations")
    return [(r["verb"], semantic_target_value(r["target"])) for r in relations or []]


@pytest.mark.trace("TC-127", "FR-014-AC-1", "FR-014-AC-5")
def test_the_manifest_declares_schedule_and_the_optional_timers_section():
    """
    The manifest exports `schedule` with its three edges, a record-section
    locator per typed value, and an optional `Timers` section on `process`.

    Assumptions:
      - `manifest.yaml` is the shipped manifest.

    Criteria:
      - `schedule` is exported, has no construct, and references
        `Schedule.json`.
      - `schedules_process`, `owned_by_role` and `anchored_on` are edge types
        with their category, each admitting only its target type.
      - Each typed value has a `section_body` locator under its heading, and
        exactly `time_basis`, `expected_output` and `on_delay` are required.
      - `process` reads `Timers` as an optional `section_body`, never as a model
        table, so a process without it is unchanged.
    """
    manifest = load_manifest()
    assert "schedule" in manifest["semantic"]["exports"]
    ot = object_type("schedule")
    assert "construct" not in ot
    assert ot["data_schema"] == {"schema": "schemas/Schedule.json"}
    assert ot["allowed_links"] == {
        verb: targets for verb, (_, targets) in SCHEDULE_EDGES.items()
    }
    for verb, (category, _) in SCHEDULE_EDGES.items():
        assert manifest["edge_types"][verb]["category"] == category, verb
        assert manifest["edge_types"][verb]["description"], verb
    found = locators(ot)
    for key, (heading, required) in SCHEDULE_SECTIONS.items():
        assert found[key] == {
            "from": "section_body",
            "after_heading": heading,
            "required": required,
        }, key
    timers = locators(object_type("process"))["timers"]
    assert timers == {
        "from": "section_body",
        "after_heading": "Timers",
        "required": False,
    }
    for loc in locators(object_type("process")).values():
        for entry in loc if isinstance(loc, list) else [loc]:
            assert entry.get("under_section") != "Timers", entry


@pytest.mark.trace("TC-128", "FR-014-AC-2", "FR-014-AC-3")
def test_the_schedule_schema_enforces_typed_values_and_timing_invariants(schedule):
    """
    `Schedule.json` admits each time basis with its required values and
    refuses a record that breaks a typed value, a relation count or a timing
    invariant.

    Assumptions:
      - Records are hand-built; `relations` entries carry verb, category and
        target as the engine lowers a `## Relationships` row.

    Criteria:
      - A local-recurrence, an elapsed-from-event and a business-day-rule
        record validate.
      - local-recurrence without `rrule` or `time_zone` fails.
      - elapsed-from-event without an `anchored_on` relation, without
        `elapsed`, or with a zero duration fails.
      - A missing or second `schedules_process`, a missing `owned_by_role`, or
        a second `anchored_on` fails.
      - A spaced or unknown `time_basis`, a malformed RRULE, time zone or
        duration, an empty statement, or an undeclared key fails.
    """
    business_day = {
        **{k: v for k, v in LOCAL.items() if k not in ("rrule", "time_zone")},
        "time_basis": "business-day-rule",
    }
    for good in (
        LOCAL,
        {**LOCAL, "rrule": "RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR;UNTIL=20271231T000000Z"},
        {**LOCAL, "time_zone": "America/Argentina/Buenos_Aires"},
        ELAPSED,
        {**ELAPSED, "elapsed": "P1DT12H"},
        {**ELAPSED, "elapsed": "PT0.5S"},
        business_day,
    ):
        assert schedule.is_valid(good), list(schedule.iter_errors(good))

    def without(record, key):
        return {k: v for k, v in record.items() if k != key}

    bad = [
        without(LOCAL, "rrule"),
        without(LOCAL, "time_zone"),
        without(ELAPSED, "elapsed"),
        {**ELAPSED, "relations": [PROCESS_EDGE, OWNER_EDGE]},
        {**ELAPSED, "elapsed": "PT0S"},
        {**ELAPSED, "elapsed": "P0D"},
        {**LOCAL, "relations": [OWNER_EDGE]},
        {**LOCAL, "relations": [PROCESS_EDGE, PROCESS_EDGE, OWNER_EDGE]},
        {**LOCAL, "relations": [PROCESS_EDGE]},
        {**LOCAL, "relations": [PROCESS_EDGE, OWNER_EDGE, OWNER_EDGE]},
        {**ELAPSED, "relations": [PROCESS_EDGE, OWNER_EDGE, ANCHOR_EDGE, ANCHOR_EDGE]},
        without(LOCAL, "relations"),
        {**LOCAL, "time_basis": "local recurrence"},
        {**LOCAL, "time_basis": "cron"},
        {**LOCAL, "rrule": "every night at two"},
        {**LOCAL, "rrule": "BYHOUR=2;FREQ=DAILY"},
        {**LOCAL, "time_zone": "Paris time"},
        {**ELAPSED, "elapsed": "4 hours"},
        {**ELAPSED, "elapsed": "P"},
        {**ELAPSED, "elapsed": "P1DT"},
        {**LOCAL, "expected_output": ""},
        without(LOCAL, "on_delay"),
        {**LOCAL, "last_run": "2026-01-05T02:00:00Z"},
    ]
    for record in bad:
        assert not schedule.is_valid(record), record


@pytest.mark.trace("TC-129", "FR-014-AC-4")
def test_process_timers_are_optional_typed_bpmn_definitions(process):
    """
    `Process.json` accepts an optional `timers` list of BPMN timer definitions
    whose value matches its kind, and a process without timers is unchanged.

    Assumptions:
      - Records are hand-built with one identity field.

    Criteria:
      - A process without `timers`, with an empty list, and with one timer of
        each kind validates.
      - An unknown kind, a value that does not match its kind, a missing
        column, or an extra column fails.
    """
    base = {"fields": [IDENTITY]}
    assert process.is_valid(base)
    assert process.is_valid({**base, "timers": []})
    assert process.is_valid({**base, "timers": TIMERS})
    date, duration, cycle = TIMERS
    for wrong in (
        {**duration, "kind": "timeSpan"},
        {**date, "value": "next monday"},
        {**duration, "value": "48 hours"},
        {**cycle, "value": "daily"},
        {k: v for k, v in date.items() if k != "value"},
        {**date, "note": "extra"},
    ):
        assert not process.is_valid({**base, "timers": [wrong]}), wrong


@pytest.mark.trace("TC-130", "FR-014-AC-6", "FR-014-AC-4")
def test_schedule_and_timer_documents_validate_and_extract_their_values(
    quire_engine, extract_document
):
    """
    The schedule skeleton, the elapsed-from-event fixture and the timers
    fixture validate under the bundle package and extract their typed values.

    Assumptions:
      - The bundle imports the `RoleSpec` `ROLE` of
        `agent-ix/spec-artifacts-process`, and the skeletons supply
        `process_001` and `event_001`.

    Criteria:
      - `validate_document` reports each document valid.
      - Extraction reports no error, the scalar sections as record keys, and
        the relations in row order with the role target kept whole.
      - The timers fixture extracts one `timers` entry per row, in row order;
        the process skeleton, which has no `## Timers`, extracts no `timers`.
    """
    for path in (SCHEDULE_SKELETON, ELAPSED_FIXTURE, TIMERS_FIXTURE):
        text = path.read_text()
        result = quire_engine.validate_document(
            frontmatter(text)["type"],
            str(PACKAGE_ROOT),
            text,
            bundle_package=BUNDLE_PACKAGE,
        )
        assert result["is_valid"], (path.name, result["errors"])

    def clean(record):
        errors = [
            d for d in record.get("diagnostics", []) if d.get("severity") == "error"
        ]
        assert not errors, errors
        return record

    skeleton = clean(extract_document(SCHEDULE_SKELETON))
    assert {k: skeleton["record"].get(k) for k in SCHEDULE_SECTIONS} == {
        "time_basis": "local-recurrence",
        "rrule": "FREQ=DAILY;BYHOUR=2;BYMINUTE=0",
        "time_zone": "Europe/Paris",
        "elapsed": None,
        "expected_output": (
            "A sweep summary listing every stalled run and the action taken"
        ),
        "on_delay": "Run as soon as the window reopens and notify the owning role",
    }
    assert edges(skeleton) == [
        ("schedules_process", PROCESS_TARGET),
        ("owned_by_role", ROLE_TARGET),
    ]

    elapsed = clean(extract_document(ELAPSED_FIXTURE))
    assert elapsed["record"]["time_basis"] == "elapsed-from-event"
    assert elapsed["record"]["elapsed"] == "PT4H"
    assert edges(elapsed) == [
        ("schedules_process", PROCESS_TARGET),
        ("owned_by_role", ROLE_TARGET),
        ("anchored_on", EVENT_TARGET),
    ]

    timed = clean(extract_document(TIMERS_FIXTURE))
    assert timed["record"]["timers"] == TIMERS
    untimed = clean(extract_document(SKELETONS_DIR / "process.md"))
    assert "timers" not in untimed.get("record", {})
