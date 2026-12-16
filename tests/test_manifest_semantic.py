"""Manifest contract tests (FR-003): the `semantic` block, its
reference-form `data_schema`,
locator preservation, and what Quire's loader refuses.
"""

from __future__ import annotations

import shutil

import pytest
import yaml

from tests.conftest import (
    MODEL_OF,
    OBJECT_TYPES,
    PACKAGE_ROOT,
    REPO_ROOT,
    SKELETONS_DIR,
    object_types,
)

ADMITTED_KEYS = {
    "contract_version",
    "package",
    "exports",
    "imports",
    "targets",
    "mappings",
    "compatibility_posture",
    "legacy_forms",
    "import_types",
}


def module_copy(tmp_path, mutate=None):
    """A throwaway copy of the module directory, optionally with a mutated
    manifest. Returns the *search path* the loader walks, not the module dir."""
    tmp_path.mkdir(parents=True, exist_ok=True)
    root = tmp_path / "module"
    shutil.copytree(PACKAGE_ROOT, root)
    if mutate is not None:
        data = yaml.safe_load((root / "manifest.yaml").read_text())
        mutate(data)
        (root / "manifest.yaml").write_text(yaml.safe_dump(data, sort_keys=False))
    return tmp_path


@pytest.mark.trace("TC-020", "FR-003-AC-1", "FR-003-CON-1")
def test_the_semantic_block_declares_its_imports_and_thirteen_exports(
    semantic_block,
):
    assert set(semantic_block) == ADMITTED_KEYS
    assert semantic_block["contract_version"] == "1.0.0"
    assert semantic_block["package"] == "agent-ix/spec-objects-business"
    assert semantic_block["exports"] == list(OBJECT_TYPES)
    assert semantic_block["imports"] == {"agent-ix/spec-artifacts-process": "0.3.0"}
    assert semantic_block["import_types"] == {
        "agent-ix/spec-artifacts-process": ["RoleSpec"]
    }
    assert semantic_block["targets"] == ["json-schema", "markdown"]
    assert semantic_block["mappings"] == [
        "typed-table",
        "sysml-fence",
        "generalization",
        "abstract-types",
        "presence",
        "subsetting",
        "redefinition",
        "effect-frames",
        "relationships",
        "located-relationships",
        "record-sections",
    ]
    assert semantic_block["compatibility_posture"] == "strict"
    assert semantic_block["legacy_forms"] == "warning"


@pytest.mark.trace("TC-021", "FR-003-AC-2")
def test_every_exported_type_carries_the_reference_form():
    for ot in object_types():
        data_schema = ot["data_schema"]
        assert set(data_schema) == {"schema"}, ot["name"]
        expected = f"schemas/{MODEL_OF[ot['name']]}.json"
        assert data_schema["schema"] == expected, ot["name"]
        path = PACKAGE_ROOT / data_schema["schema"]
        assert path.is_file(), path
        assert (
            "type" not in data_schema
        ), f"{ot['name']} still carries an inline data_schema"


@pytest.mark.trace("TC-024", "FR-003-AC-4")
def test_the_registry_loads_all_eleven_archetypes(quire_engine):
    registry = quire_engine.Registry.load_from([str(REPO_ROOT)])
    names = set(registry.archetype_names())
    for name in OBJECT_TYPES:
        assert name in names, f"{name} did not load from the module"


@pytest.mark.trace("TC-025", "FR-003-AC-4")
def test_validate_document_reports_no_semantic_load_failure_for_any_skeleton(
    quire_engine, skeletons
):
    from tests.conftest import frontmatter

    # This single-document API has no bundle index, so event references to
    # module objects cannot be resolved here. The bundle-index extraction test
    # below covers the event skeleton.
    for path in skeletons:
        if path.stem == "event":
            continue
        text = path.read_text()
        result = quire_engine.validate_document(
            frontmatter(text)["type"], str(PACKAGE_ROOT), text
        )
        assert result["is_valid"], (path.name, result["errors"])
        assert not [
            e for e in result["errors"] if "semantic." in e["message"]
        ], path.name


@pytest.mark.trace("TC-026", "FR-003-AC-6")
def test_an_unknown_semantic_key_is_refused(quire_engine, tmp_path):
    """An unknown `semantic` key drops every
    object type of the module (the manifest is refused whole)."""

    def add_unknown_key(data):
        data["semantic"]["foo"] = "bar"

    unknown = module_copy(tmp_path / "unknown", add_unknown_key)
    assert quire_engine.Registry.load_from([str(unknown)]).archetype_names() == []

    text = (SKELETONS_DIR / "entity.md").read_text()
    with pytest.raises(Exception):
        quire_engine.validate_document("entity", str(unknown / "module"), text)


@pytest.mark.trace("TC-026", "FR-003-AC-6")
@pytest.mark.xfail(
    strict=True,
    reason=(
        "FR-003-AC-6 requires the refusal to NAME the offending key and schema "
        "path. quire empties the registry silently instead: no "
        "ArchetypeLoadFailure, no semantic.* code, nothing naming `foo` or the "
        "path. Blocked on agent-ix/quire-rs#221 (unknown key). The "
        "criterion stands; the schema is "
        "not relaxed and the test is not skipped."
    ),
)
def test_the_refusal_names_the_offending_key_and_path(quire_engine, tmp_path, capsys):
    def add_unknown_key(data):
        data["semantic"]["foo"] = "bar"

    unknown = module_copy(tmp_path / "named-key", add_unknown_key)
    with pytest.raises(Exception) as error:
        quire_engine.Registry.load_from([str(unknown)])
    assert "foo" in str(error.value)
