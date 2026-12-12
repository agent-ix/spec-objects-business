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
)
from tests.test_model_tables import table_rows
from tests.test_relationships import (
    assert_located_rows,
    extract_document,
    relationship_document,
)
from tests.test_role_schemas import RELATION, ok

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
    "state_machine": COMMON | {"states", "transitions"},
    "process": COMMON | {"steps", "states", "emits"},
    "enumeration": {"values", "clauses"},
    "population": {"extent", "members", "clauses"},
    "variant_set": {"variants", "clauses"},
    "graph": {"clauses"},
}

# Keys quoin FR-123 leaves unmapped: no schema declares them.
UNMAPPED = ("owner", "ubiquitous_language")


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
    identity = {
        "name": "case_id",
        "identity": True,
        "type": {
            "target": "String",
            "multiplicity": {"lower": 1, "upper": 1, "ordered": False, "unique": False},
        },
    }
    base = {"fields": [identity]}
    assert ok(process, {**base, "states": [{"value": "open", "doc": "Being worked"}]})
    assert not ok(process, {**base, "states": [{"doc": "no value"}]})
    assert ok(domain, {"relations": [RELATION]})
    assert not ok(domain, {"members": [RELATION]})
    assert not ok(domain, {"ubiquitous_language": "prose"})


@pytest.mark.trace("TC-113", "FR-010-AC-3")
def test_record_sections_is_named_and_event_source_is_one_inline_id_section():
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
    quire_engine, semantic_module
):
    assert "members" not in locators(object_type("aggregate_root"))
    schema = json.loads((SCHEMAS_DIR / "AggregateRoot.json").read_text())
    assert schema["properties"]["members"]["readOnly"] is True
    assert "members" not in schema["required"]

    authored_members = []
    for name in ("aggregate_root.md", "aggregate_root.sysml.md"):
        text = (SKELETONS_DIR / name).read_text()
        assert "## Members" not in text.splitlines()
        authored_members.append(
            [
                row
                for row in table_rows(text, "Relationships")
                if row[1] in {"aggregates", "contains"}
            ]
        )
        text = relationship_document(text)
        record = extract_document(
            quire_engine, semantic_module, "aggregate_root", text, name
        )
        assert not [
            d for d in record["diagnostics"] if d["severity"] == "error"
        ], record
        rows = assert_located_rows(record, text, name)
        assert record["record"]["members"] == [r for r in rows if r["composite"]]
        assert [r["name"] for r in record["record"]["members"]] == ["lines", "totals"]
    assert authored_members[0] == authored_members[1]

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
    assert rows and {row[1] for row in rows} == {"contains"}
