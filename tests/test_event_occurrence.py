"""Event occurrence-field tests (FR-004, PLAT-2214).

`Event.json` requires one field whose type targets the kernel `Timestamp`
scalar. The pinned semantic-core grammar writes that target as the bare token
`Timestamp`; the Quire engine extracts a `Timestamp` Type cell as the tagged
`{"kind": "KernelScalar", "value": "Timestamp"}`. The occurrence marker admits
both forms and nothing else.
"""

from __future__ import annotations

import pytest

from tests.conftest import (
    PACKAGE_ROOT,
    POSITIVE_DIR,
    frontmatter,
    object_type,
    semantic_target_value,
)
from tests.test_role_schemas import field

OCCURRENCE_FIXTURE = POSITIVE_DIR / "event-timestamp-occurrence.md"


@pytest.mark.trace("TC-125", "FR-004-AC-13")
def test_the_occurrence_marker_admits_both_timestamp_target_forms(schema_registry):
    """
    The occurrence marker accepts a `Timestamp` target in the bare and the
    tagged form, and refuses every other target.

    Assumptions:
      - `OccurrenceField.json` and `OccurrenceTypeRef.json` are the committed
        emitter output.

    Criteria:
      - The bare token `Timestamp` and the tagged
        `{"kind": "KernelScalar", "value": "Timestamp"}` both validate.
      - A tagged `Duration`, a tagged `SemanticId` whose value reads
        `Timestamp`, a tagged target missing `kind`, and a bare `Duration`
        each fail.
    """
    occurrence_field = schema_registry("OccurrenceField")
    tagged = {"kind": "KernelScalar", "value": "Timestamp"}
    assert occurrence_field.is_valid(field("occurred_at", "Timestamp"))
    assert occurrence_field.is_valid(field("occurred_at", tagged))
    for wrong in (
        {"kind": "KernelScalar", "value": "Duration"},
        {"kind": "SemanticId", "value": "Timestamp"},
        {"value": "Timestamp"},
        "Duration",
    ):
        assert not occurrence_field.is_valid(field("occurred_at", wrong)), wrong


@pytest.mark.trace("TC-126", "FR-004-AC-13")
def test_a_timestamp_row_satisfies_the_event_occurrence_rule(
    quire_engine, semantic_module, bundle_index
):
    """
    An event whose `## Properties` table has an `occurred_at | Timestamp | 1..1`
    row validates, and the engine extracts that row's target as `Timestamp`.

    Assumptions:
      - The fixture names kernel scalars only, so `validate_document` needs no
        bundle index.

    Criteria:
      - `validate_document` reports the fixture valid, with no
        `semantic.record-invalid` error.
      - The extracted `occurred_at` field targets `Timestamp`, in whichever
        form the engine emits.
    """
    text = OCCURRENCE_FIXTURE.read_text()
    front = frontmatter(text)
    result = quire_engine.validate_document(front["type"], str(PACKAGE_ROOT), text)
    assert result["is_valid"], result["errors"]
    assert not [
        e for e in result["errors"] if "semantic.record-invalid" in e["message"]
    ], result["errors"]

    record = quire_engine.extract_semantic(
        {
            "markdown": text,
            "module": semantic_module,
            "path": str(OCCURRENCE_FIXTURE),
            "sourceIdentity": f"ix://agent-ix/spec-objects-business/{front['id']}",
            "bundle": bundle_index,
            "bodyExtraction": object_type(front["object"])["body_extraction"],
        }
    )
    fields = {decl["name"]: decl for decl in record.get("fields") or []}
    assert (
        semantic_target_value(fields["occurred_at"]["type"]["target"]) == "Timestamp"
    ), record
