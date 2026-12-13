"""Skeleton fixture tests (FR-005): the skeletons as executable typed
fixtures, and the negative
fixtures that pin what the schemas and the engine refuse.

Two resolution paths are exercised and are kept distinct: `validate_document`
runs the module's own registry over one document, while `extract_semantic`
runs under a bundle index built from the skeleton frontmatter. Only the second
can resolve a `Type` cell that names another skeleton.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

from tests.conftest import (
    BUNDLE_PACKAGE,
    NEGATIVE_DIR,
    PACKAGE_ROOT,
    SKELETONS_DIR,
    frontmatter,
    locators,
    object_type,
    object_types,
    semantic_target_value,
)

KERNEL_SCALARS = {
    "UUID",
    "Boolean",
    "Integer",
    "Decimal",
    "String",
    "Timestamp",
    "Duration",
    "Bytes",
    "JsonObject",
}

IDENTIFIER = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")

INVARIANT_BEARING = {
    "entity",
    "nested_entity",
    "value_object",
    "aggregate_root",
    "event",
    "state_machine",
    "process",
}
FIELD_BEARING = INVARIANT_BEARING
OPERATION_BEARING = {"repository", "state_machine"}
ALTERNATES = {"entity", "aggregate_root", "value_object"}


def skeleton_paths() -> list:
    return sorted(SKELETONS_DIR.glob("*.md"))


def extract(quire_engine, module, bundle, path):
    return quire_engine.extract_semantic(
        {
            "markdown": path.read_text(),
            "module": module,
            "path": str(path),
            "sourceIdentity": f"ix://agent-ix/spec-objects-business/{frontmatter(path.read_text())['id']}",
            "bundle": bundle,
            "bodyExtraction": object_type(frontmatter(path.read_text())["object"])[
                "body_extraction"
            ],
        }
    )


@pytest.mark.trace("TC-050", "FR-005-AC-1")
def test_every_skeleton_validates_with_no_error(quire_engine, skeletons):
    # validate_document has no bundle index; event's Money reference is
    # verified by the bundle-index extraction test below.
    for path in skeletons:
        if path.stem == "event":
            continue
        text = path.read_text()
        result = quire_engine.validate_document(
            frontmatter(text)["type"], str(PACKAGE_ROOT), text
        )
        assert result["is_valid"], (path.name, result["errors"])
        assert not [
            e for e in result["errors"] if "semantic.record-invalid" in e["message"]
        ], path.name


@pytest.mark.trace("TC-051", "FR-005-AC-2", "FR-005-CON-2")
def test_table_and_sysml_skeletons_extract_to_identical_fields(
    quire_engine, semantic_module, bundle_index
):
    for name in sorted(ALTERNATES):
        table = extract(
            quire_engine, semantic_module, bundle_index, SKELETONS_DIR / f"{name}.md"
        )
        fence = extract(
            quire_engine,
            semantic_module,
            bundle_index,
            SKELETONS_DIR / f"{name}.sysml.md",
        )
        assert table["fieldsForm"] == "table", name
        assert fence["fieldsForm"] == "fence", name
        assert table["fields"] == fence["fields"], name
        if name == "aggregate_root":
            (lines,) = (field for field in table["fields"] if field["name"] == "lines")
            assert lines["type"]["multiplicity"] == {
                "lower": 0,
                "ordered": False,
                "unique": False,
            }
            for skeleton in (table, fence):
                features = (skeleton.get("model") or {}).get("fieldFeatures", [])
                assert all(
                    feature["field"] != "lines" or feature.get("presence") != "required"
                    for feature in features
                )


@pytest.mark.trace("TC-052", "FR-005-AC-3")
def test_under_the_bundle_index_every_skeleton_extracts_clean(
    quire_engine, semantic_module, bundle_index
):
    for path in skeleton_paths():
        record = extract(quire_engine, semantic_module, bundle_index, path)
        diagnostics = record.get("diagnostics", [])
        assert not [d for d in diagnostics if d.get("severity") == "error"], (
            path.name,
            diagnostics,
        )
        assert not [
            d for d in diagnostics if d.get("code") == "semantic.unresolved-type"
        ], (path.name, diagnostics)
        for decl in record.get("fields") or []:
            target = semantic_target_value(decl["type"]["target"])
            if target in KERNEL_SCALARS:
                continue
            assert target.startswith("ix://agent-ix/spec-objects-business/type/"), (
                path.name,
                target,
            )


@pytest.mark.trace("TC-053", "FR-005-AC-4")
def test_availability_states_match_each_type(
    quire_engine, semantic_module, bundle_index
):
    for path in skeleton_paths():
        name = frontmatter(path.read_text())["object"]
        record = extract(quire_engine, semantic_module, bundle_index, path)
        availability = record["availability"]
        expected = {
            "fields": "available" if name in FIELD_BEARING else "not_applicable",
            "clauses": "available" if name in INVARIANT_BEARING else "not_applicable",
            "operations": (
                "available" if name in OPERATION_BEARING else "not_applicable"
            ),
        }
        actual = {kind: availability[kind]["state"] for kind in expected}
        assert actual == expected, (path.name, actual)


# The FR-007 relationship negatives TC-054 requires by name.
RELATIONSHIP_FIXTURES = {
    "entity-relationships-unknown-verb.md",
    "entity-relationships-inverse-verb.md",
    "entity-relationships-target-not-allowed.md",
    "entity-relationships-bad-multiplicity.md",
    "entity-relationships-as-list.md",
    "value_object-relationships.md",
}


# The negative refused through its `Post:` line naming an undeclared clause.
POST_CLAUSE_FIXTURE = "operation-dangling-post-clause.md"


def _assert_fails_for_its_own_reason(quire_engine, path):
    text = path.read_text()
    front = frontmatter(text)
    assert front["because"], f"{path.name} does not say why it must fail"
    result = quire_engine.validate_document(
        front["type"], str(PACKAGE_ROOT), text, bundle_package=BUNDLE_PACKAGE
    )
    assert not result["is_valid"], path.name
    messages = [e["message"] for e in result["errors"]]
    assert any(front["expect"] in m for m in messages), (path.name, messages)
    # The fixture must fail for its own reason, not merely with its code:
    # five of them surface as `semantic.record-invalid`.
    hit = next(m for m in messages if front["expect"] in m)
    assert len(hit) > len(front["expect"]), f"{path.name}: the error carries no detail"
    return front["expect"]


@pytest.mark.trace("TC-054", "FR-005-AC-5")
def test_a_dangling_post_clause_is_refused(quire_engine):
    path = NEGATIVE_DIR / POST_CLAUSE_FIXTURE
    assert _assert_fails_for_its_own_reason(quire_engine, path) == (
        "semantic.dangling-clause-ref"
    )


@pytest.mark.trace("TC-054", "FR-005-AC-5")
def test_every_negative_fixture_fails_for_its_own_reason(quire_engine):
    fixtures = sorted(NEGATIVE_DIR.glob("*.md"))
    assert (
        len(fixtures) >= 26
    ), "the twenty-six named negative cases are not all present"
    names = {path.name for path in fixtures}
    assert RELATIONSHIP_FIXTURES <= names, RELATIONSHIP_FIXTURES - names
    assert POST_CLAUSE_FIXTURE in names
    expected_codes = {
        "semantic.record-invalid",
        "semantic.properties-both-forms",
        "semantic.dangling-clause-ref",
        "semantic.invalid-type-token",
        "semantic.feature-not-extractable",
        "semantic.unknown-state",
        "semantic.unknown-trigger",
        "semantic.invalid-model-cell",
        "semantic.duplicate-model-entry",
    }
    seen: set[str] = set()
    for path in fixtures:
        front = frontmatter(path.read_text())
        assert front["expect"] in expected_codes, path.name
        seen.add(front["expect"])
        _assert_fails_for_its_own_reason(quire_engine, path)
    assert seen == expected_codes


@pytest.mark.trace("TC-055", "FR-005-AC-6")
def test_every_skeleton_heading_is_asserted_and_every_required_heading_is_present():
    for path in skeleton_paths():
        text = path.read_text()
        name = frontmatter(text)["object"]

        # A locator names its heading with `after_heading` (section_body,
        # code_block) or `under_section` (table_row).
        def heading_of(loc):
            return loc.get("after_heading") or loc.get("under_section")

        asserted = {
            heading_of(loc)
            for loc in locators(object_type(name)).values()
            if heading_of(loc)
        }
        required = {
            heading_of(loc)
            for loc in locators(object_type(name)).values()
            if loc.get("required") and heading_of(loc)
        }
        body = re.sub(r"^```.*?^```\s*$", "", text, flags=re.DOTALL | re.MULTILINE)
        headings = {
            m.group(1).strip() for m in re.finditer(r"^## (.+)$", body, re.MULTILINE)
        }
        assert headings <= asserted, (path.name, headings - asserted)
        assert required <= headings, (path.name, required - headings)


@pytest.mark.trace("TC-056", "FR-005-AC-7")
def test_every_skeleton_is_placeholder_free():
    tokens = ("TODO", "TBD", "{{", "}}", "XXX", "FIXME", "lorem ipsum")
    for path in skeleton_paths():
        body = re.sub(
            r"^---\n.*?\n---\n", "", path.read_text(), count=1, flags=re.DOTALL
        )
        body = re.sub(r"<!--.*?-->", "", body, flags=re.DOTALL)
        for token in tokens:
            assert token.lower() not in body.lower(), (path.name, token)
        assert len(body.strip()) > 200, path.name


@pytest.mark.trace("TC-057", "FR-005-CON-2")
def test_a_properties_section_with_both_forms_is_refused(quire_engine):
    path = NEGATIVE_DIR / "properties-both-forms.md"
    text = path.read_text()
    result = quire_engine.validate_document(
        frontmatter(text)["type"], str(PACKAGE_ROOT), text
    )
    assert not result["is_valid"]
    assert any(
        "semantic.properties-both-forms" in e["message"] for e in result["errors"]
    )


@pytest.mark.trace("TC-058", "FR-005-CON-1")
def test_the_branch_edits_no_corpus_repository_or_vendored_fixture():
    """FR-005-CON-1, inspection over the tracked tree.

    Stated over the tracked tree, not a diff against a moving ref, whose meaning
    changes once the branch merges. It says these paths are absent from the
    repository at all, not merely that one branch left them alone.
    """
    from tests.conftest import REPO_ROOT

    listing = subprocess.run(
        ["git", "-C", str(REPO_ROOT), "ls-files"],
        capture_output=True,
        text=True,
        check=False,
    )
    if listing.returncode != 0:
        pytest.fail(f"cannot list the tracked tree: {listing.stderr.strip()}")
    tracked = [line for line in listing.stdout.splitlines() if line]
    assert tracked, "the repository tracks no files, so this gate did not run"
    for path in tracked:
        assert not path.startswith("corpus/"), path
        assert "fixtures/semantic-module" not in path, path
        assert "/vendor/" not in path, path


@pytest.mark.trace("TC-059", "FR-005-AC-8")
def test_skeleton_titles_are_distinct_identifiers_and_object_equals_type():
    titles: dict[str, str] = {}
    for path in skeleton_paths():
        front = frontmatter(path.read_text())
        title = front["title"]
        assert IDENTIFIER.match(title), (path.name, title)
        assert title not in KERNEL_SCALARS, (path.name, title)
        assert front["object"] == front["type"], path.name
        stem = path.stem.removesuffix(".sysml")
        owner = titles.setdefault(title, stem)
        assert owner == stem, f"{title} is used by both {owner} and {stem}"
    declared = {ot["name"] for ot in object_types()}
    assert set(titles.values()) == declared


#: Skeleton -> the section whose removal drops a member the construct requires.
REQUIRED_MEMBER_REMOVED = (
    ("nested_entity", "Properties"),
    ("event", "Properties"),
)


@pytest.mark.trace("TC-123", "FR-012-AC-2")
@pytest.mark.parametrize(("name", "heading"), REQUIRED_MEMBER_REMOVED)
def test_a_skeleton_without_a_required_member_is_refused_as_record_invalid(
    quire_engine, name, heading
):
    text = (SKELETONS_DIR / f"{name}.md").read_text()
    cut = re.sub(rf"(?ms)^## {heading}\n.*?(?=^## |\Z)", "", text)
    assert cut != text
    result = quire_engine.validate_document(
        name, str(PACKAGE_ROOT), cut, bundle_package=BUNDLE_PACKAGE
    )
    messages = [e["message"] for e in result["errors"]]
    assert any(
        "semantic.record-invalid" in m and "is a required property" in m
        for m in messages
    ), messages


@pytest.mark.trace("TC-123", "FR-012-AC-2")
@pytest.mark.parametrize(
    ("heading", "member"),
    [(None, None), ("Properties", "fields"), ("Invariants", "clauses")],
    ids=["intact", "missing-fields", "missing-clauses"],
)
def test_indexed_aggregate_requires_its_fields_and_clauses(tmp_path, heading, member):
    executable = shutil.which("quire")
    assert executable, "Install @agent-ix/quire-cli@0.56.1 on PATH."

    spec = tmp_path / "spec"
    spec.mkdir()
    for skeleton in skeleton_paths():
        if not skeleton.name.endswith(".sysml.md"):
            shutil.copyfile(skeleton, spec / skeleton.name)

    aggregate = spec / "aggregate_root.md"
    if heading is not None:
        text = aggregate.read_text()
        cut = re.sub(rf"(?ms)^## {heading}\n.*?(?=^## |\Z)", "", text)
        assert cut != text
        aggregate.write_text(cut)

    result = subprocess.run(
        [
            executable,
            "validate",
            "--okf",
            "--strict",
            "--diagnostics-format",
            "json",
            "--repo",
            f"{BUNDLE_PACKAGE}={tmp_path}",
            "--module",
            str(PACKAGE_ROOT),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if member is None:
        assert result.returncode == 0, result.stderr
        return
    assert result.returncode == 3, result.stderr

    diagnostics = [json.loads(line) for line in result.stderr.splitlines() if line]
    errors = [entry for entry in diagnostics if entry["kind"] == "ValidationError"]
    assert len(errors) == 1, errors
    (failure,) = errors
    assert Path(failure["path"]).resolve() == aggregate.resolve(), failure
    assert failure["line"] == 1, failure
    assert failure["reason"] == "semantic", failure
    assert "semantic.record-invalid:" in failure["message"], failure
    assert (
        f'at {member}: "{member}" is a required property' in failure["message"]
    ), failure


@pytest.mark.trace("TC-123", "FR-012-AC-3")
def test_an_operations_section_holding_only_subsections_validates(quire_engine):
    text = (SKELETONS_DIR / "state_machine.md").read_text()
    bare = re.sub(r"(?ms)(^## Operations\n)\n.*?(?=^### )", r"\1\n", text)
    assert bare != text
    result = quire_engine.validate_document(
        "state_machine", str(PACKAGE_ROOT), bare, bundle_package=BUNDLE_PACKAGE
    )
    assert result["is_valid"], result["errors"]
