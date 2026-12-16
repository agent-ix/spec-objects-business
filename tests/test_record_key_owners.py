"""Record-key owners (FR-010): every key a record schema declares has one
authored source, the keys quoin FR-123 leaves unmapped are not declared, and
the module names the sections that fill the rest."""

from __future__ import annotations

import json
import re

import pytest

from tests.conftest import (
    BUNDLE_PACKAGE,
    MODEL_OF,
    NEGATIVE_DIR,
    OBJECT_TYPES,
    PACKAGE_ROOT,
    SCHEMAS_DIR,
    SKELETONS_DIR,
    frontmatter,
    load_manifest,
    locators,
    object_type,
    semantic_target_value,
)
from tests.test_model_tables import table_rows
from tests.test_relationships import (
    assert_located_rows,
    extract_document,
    relationship_document,
)
from tests.test_role_schemas import OPERATION, RELATION, field, ok
from tests.test_skeletons_semantic import extract as extract_skeleton

COMMON = {"fields", "clauses", "operations", "operationExpressions"}

# The keys each object type's record schema may declare (FR-010). `members` is
# allowed only on `aggregate_root` (FR-123) and, unmapped, on `population`,
# whose `extent` is unmapped too.
ALLOWED_KEYS = {
    "domain": {"relations", "vocabulary"},
    "entity": {"fields", "relations", "clauses", "operations", "operationExpressions"},
    "value_object": {"fields", "clauses"},
    "aggregate_root": COMMON | {"relations", "members", "emits"},
    "nested_entity": {"fields", "clauses", "operations", "operationExpressions"},
    "repository": {"operations", "persists"},
    "event": {"fields", "clauses", "source"},
    "state_machine": COMMON | {"stateField", "states", "transitions"},
    "process": COMMON | {"steps", "timers", "states", "emits"},
    "schedule": {
        "time_basis",
        "rrule",
        "time_zone",
        "elapsed",
        "expected_output",
        "on_delay",
        "relations",
    },
    "enumeration": {"values", "clauses"},
    "population": {"extent", "members", "clauses"},
    "variant_set": {"variants", "clauses"},
    "graph": {"clauses"},
}

# Keys quoin FR-123 leaves unmapped: no schema declares them.
UNMAPPED = ("owner", "ubiquitous_language")


class TestStateMachineRecordKey:
    """The state-machine binding has a single optional authored source."""

    @pytest.mark.trace("TC-125", "FR-010-AC-8")
    def test_state_field_is_an_optional_identifier(self, schema_registry):
        """Validate a state-machine record with and without a binding.

        Assumptions:
            The operations list otherwise satisfies the sealed record schema.

        Criteria:
            An identifier or absence admits. A malformed identifier fails.
        """
        machine = schema_registry("StateMachine")
        record = {"operations": [OPERATION]}
        assert ok(machine, record)
        assert ok(machine, {**record, "stateField": "current_state"})
        for invalid in (None, "current state", "ix://example.com/current_state"):
            assert not ok(machine, {**record, "stateField": invalid})

    @pytest.mark.trace("TC-125", "FR-010-AC-8")
    def test_state_field_section_produces_a_located_record_key(
        self, quire_engine, semantic_module, bundle_index
    ):
        """Read the authored binding and compare to the unbound skeleton.

        Assumptions:
            The skeleton advertises the section and declares `current_state`.

        Criteria:
            Only the authored section emits the property name and its locus.
        """
        path = SKELETONS_DIR / "state_machine.md"
        unbound = path.read_text()
        assert 'Optional "## State Field"' in unbound
        bound = unbound.replace(
            "\n## Invariants\n",
            "\n## State Field\n\n`current_state`\n\n## Invariants\n",
            1,
        )
        for text, name in ((unbound, None), (bound, "current_state")):
            result = extract_document(
                quire_engine,
                semantic_module,
                "state_machine",
                text,
                path.name,
                bundle=bundle_index,
            )
            assert result["record"].get("stateField") == name
            spans = [
                entry["sourceSpan"]
                for entry in result.get("recordSources", [])
                if entry["key"] == "stateField"
            ]
            if name is None:
                assert "stateField" not in result["record"]
                assert not spans
            else:
                (span,) = spans
                assert span["path"] == path.name
                assert (
                    span["startLine"] == text.splitlines().index("## State Field") + 1
                )
                assert span["endLine"] == text.splitlines().index("`current_state`") + 1


def declared_keys(name: str) -> set[str]:
    schema = json.loads((SCHEMAS_DIR / f"{MODEL_OF[name]}.json").read_text())
    return set(schema["properties"])


@pytest.mark.trace("TC-111", "FR-010-AC-1")
def test_every_declared_record_key_has_one_owner_and_the_unmapped_keys_are_absent():
    for name in OBJECT_TYPES:
        keys = declared_keys(name)
        assert keys <= ALLOWED_KEYS[name], (name, keys - ALLOWED_KEYS[name])
        assert not keys & set(UNMAPPED), (name, keys & set(UNMAPPED))
    assert "members" not in declared_keys("domain")
    assert "relations" in declared_keys("domain")
    assert "states" in declared_keys("process")


@pytest.mark.trace("TC-112", "FR-010-AC-2")
def test_process_states_and_domain_relations_validate_and_domain_members_do_not(
    schema_registry,
):
    process = schema_registry("Process")
    domain = schema_registry("Domain")
    base = {"fields": [field("case_id", identity=True)]}
    assert ok(process, {**base, "states": [{"value": "open", "doc": "Being worked"}]})
    assert not ok(process, {**base, "states": [{"doc": "no value"}]})
    assert ok(domain, {"relations": [RELATION]})
    assert not ok(domain, {"members": [RELATION]})
    assert not ok(domain, {"ubiquitous_language": "prose"})


@pytest.mark.trace("TC-113", "FR-010-AC-3")
def test_record_sections_is_named_and_event_source_is_one_inline_id_section(
    quire_engine, semantic_module
):
    manifest = load_manifest()
    assert "record-sections" in manifest["semantic"]["mappings"]
    assert locators(object_type("event"))["source"] == {
        "from": "section_body",
        "after_heading": "Source",
        "required": False,
    }
    text = (SKELETONS_DIR / "event.md").read_text()
    body = re.search(r"^## Source\s*$(.*?)(?=^## |\Z)", text, re.S | re.M).group(1)
    (inline_id,) = re.fullmatch(r"\s*`([^`\s]+)`\s*", body).groups()
    published_by = {
        frontmatter(p.read_text())["id"]: frontmatter(p.read_text())["object"]
        for p in SKELETONS_DIR.glob("*.md")
    }
    assert published_by[inline_id] == "aggregate_root"
    record = extract_document(quire_engine, semantic_module, "event", text)
    assert record["record"]["source"] == f"ix://{BUNDLE_PACKAGE}/{inline_id}"


@pytest.mark.trace("TC-114", "FR-010-AC-4")
def test_nested_entity_parent_is_prose_and_no_skeleton_authors_an_owner_section():
    parent = locators(object_type("nested_entity"))["parent"]
    assert parent == {
        "from": "section_body",
        "after_heading": "Parent",
        "required": True,
    }
    for path in SKELETONS_DIR.glob("*.md"):
        assert not re.search(
            r"^## (Owner|Extent|Emits|Persists)\s*$", path.read_text(), re.M
        )


@pytest.mark.trace("TC-115", "FR-010-AC-5")
def test_aggregate_membership_is_derived_from_the_same_rows_in_both_skeletons(
    quire_engine, semantic_module, bundle_index
):
    assert "members" not in locators(object_type("aggregate_root"))
    schema = json.loads((SCHEMAS_DIR / "AggregateRoot.json").read_text())
    assert schema["properties"]["members"]["readOnly"] is True
    assert "members" not in schema["required"]

    for name in ("aggregate_root.md", "aggregate_root.sysml.md"):
        path = SKELETONS_DIR / name
        text = path.read_text()
        assert "## Members" not in text.splitlines()
        assert table_rows(text, "Relationships") == [
            ["lines", "aggregates", "nested_entity_001", "0..*"],
            ["placed", "emits", "event_001", "0..1"],
        ]
        skeleton = extract_skeleton(quire_engine, semantic_module, bundle_index, path)
        fields = {decl["name"]: decl["type"] for decl in skeleton["fields"]}
        targets = {
            "status": "enumeration_001",
            "subtotal": "value_object_001",
            "shipping_fee": "value_object_001",
            "grand_total": "value_object_001",
        }
        for field_name, target in targets.items():
            type_decl = fields[field_name]
            assert semantic_target_value(type_decl["target"]) == (
                f"ix://{BUNDLE_PACKAGE}/type/{target}"
            )
            assert type_decl["multiplicity"] == {
                "lower": 1,
                "upper": 1,
                "ordered": False,
                "unique": False,
            }
        text = relationship_document(text)
        record = extract_document(
            quire_engine, semantic_module, "aggregate_root", text, name
        )
        assert not [
            d for d in record["diagnostics"] if d["severity"] == "error"
        ], record
        rows = assert_located_rows(record, text, name)
        assert record["record"]["members"] == [r for r in rows if r["composite"]]
        assert [r["name"] for r in record["record"]["members"]] == ["lines"]

    path = NEGATIVE_DIR / "aggregate_root-obsolete-members-table.md"
    text = relationship_document(path.read_text())
    header = text.splitlines().index("| Member | Multiplicity |") + 1
    expectation = frontmatter(text)["expect"]
    validation = quire_engine.validate_document(
        "aggregate_root", str(PACKAGE_ROOT), text, bundle_package=BUNDLE_PACKAGE
    )
    (error,) = validation["errors"]
    assert error["message"].startswith(expectation + ":")
    assert error["line"] == header
    record = extract_document(quire_engine, semantic_module, "aggregate_root", text)
    (diagnostic,) = [d for d in record["diagnostics"] if d["severity"] == "error"]
    assert diagnostic["code"] == expectation
    assert diagnostic["reason"] == "aggregate-members-table"
    assert diagnostic["sourceSpan"]["startLine"] == header


@pytest.mark.trace("TC-116", "FR-010-AC-6")
def test_domain_skeleton_validates_and_authors_contains_relationships(
    quire_engine,
):
    text = (SKELETONS_DIR / "domain.md").read_text()
    result = quire_engine.validate_document(
        "domain",
        str(PACKAGE_ROOT),
        text,
        bundle_package="agent-ix/spec-objects-business",
    )
    assert result["is_valid"], result["errors"]
    rows = table_rows(text, "Relationships")
    assert rows == [
        ["orders", "contains", "aggregate_root_001", "0..*"],
        ["customers", "contains", "entity_001", "0..*"],
        ["order_lifecycle", "contains", "state_machine_001", "0..*"],
    ]


@pytest.mark.trace("FR-010-AC-7")
def test_business_roots_delegate_document_fields_to_the_enterprise_profile():
    """Check the manifest and all thirteen declaration payloads together.

    Assumptions:
        The manifest maps each type to one emitted schema.

    Criteria:
        Every schema stays closed with only domain keys. No document metadata
        enters the payload or displaces the stricter standalone frontmatter.
    """
    manifest = load_manifest()
    assert manifest.get("core_record") == {
        "version": "1.0.0",
        "profile": {
            "owner": "agent-ix/spec-objects-enterprise",
            "id": "enterprise",
            "version": "1.0.0",
        },
    }
    types = {entry["name"]: entry for entry in manifest["object_types"]}
    assert set(types) == set(ALLOWED_KEYS)
    for name, entry in types.items():
        assert entry["frontmatter_schema_ref"] == "schemas/ObjectFrontmatter.json"
        path = entry["data_schema"]["schema"]
        assert path == f"schemas/{MODEL_OF[name]}.json"
        schema = json.loads((PACKAGE_ROOT / path).read_text())
        assert schema["unevaluatedProperties"] == {"not": {}}, name
        assert set(schema["properties"]) <= ALLOWED_KEYS[name], name
        assert set(schema.get("required", [])) <= ALLOWED_KEYS[name], name


@pytest.mark.trace("FR-010-AC-7", "FR-009-AC-3")
def test_core_record_and_local_id_constraints_apply_together(quire_engine):
    """Exercise shared and business-specific rules on an enumeration.

    Assumptions:
        The enumeration example includes optional metadata and a valid ID.

    Criteria:
        A well-formed hyphenated ID works alongside enterprise metadata.
        Invalid metadata, a legacy audience or a repeated hyphen fails.
    """
    text = (SKELETONS_DIR / "enumeration.md").read_text()
    text = text.replace("enumeration_001", "ENUM-001")
    valid = quire_engine.validate_document("enumeration", str(PACKAGE_ROOT), text)
    assert valid["is_valid"], valid["errors"]
    for source, bad in (
        ("id: ENUM-001", "id: ENUM--001"),
        ("classification: staff", "classification: internal"),
        ("classification: staff", "audience: staff"),
        ("status: draft", "status: false"),
        ('updated: "2026-12-01"', 'updated: "2026-09-31"'),
    ):
        result = quire_engine.validate_document(
            "enumeration", str(PACKAGE_ROOT), text.replace(source, bad, 1)
        )
        assert not result["is_valid"], bad
        messages = [e["message"] for e in result["errors"]]
        assert any(bad.split(":")[0] in message for message in messages), messages
        if bad.startswith("audience:"):
            assert any("classification" in message for message in messages), messages
