"""Shared fixtures for the module's test suite.

Two policies are enforced here and nowhere else:

* **The engine is a hard dependency of the semantic rows.** ``quire`` is a
  dev dependency resolved from ``internal-pypi`` (``poetry install``). When it
  is absent the semantic tests **fail**; they never skip, because a skipped
  row is not coverage (FR-005).
* **The emitted schemas are read from the committed tree**, and every
  ``$ref`` to semantic-core resolves against the package the toolchain
  installs, so a record test validates against the real bytes.
"""

from __future__ import annotations

import json
import pathlib
import re
import subprocess
from typing import Any

import pytest
import yaml

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
PACKAGE_ROOT = REPO_ROOT / "spec_objects_business"
# The bundle every skeleton and fixture belongs to: relationship targets
# qualify under it (FR-007).
BUNDLE_PACKAGE = "agent-ix/spec-objects-business"
MANIFEST_PATH = PACKAGE_ROOT / "manifest.yaml"
SCHEMAS_DIR = PACKAGE_ROOT / "schemas"
SKELETONS_DIR = PACKAGE_ROOT / "skeletons"
NEGATIVE_DIR = REPO_ROOT / "tests" / "fixtures" / "negative"
POSITIVE_DIR = REPO_ROOT / "tests" / "fixtures" / "positive"
SEMANTIC_CORE_DIR = (
    REPO_ROOT
    / "node_modules"
    / "@agent-ix"
    / "semantic-core"
    / "generated"
    / "json-schema"
)

SEMANTIC_CORE_VERSION = json.loads((REPO_ROOT / "package.json").read_text())[
    "devDependencies"
]["@agent-ix/semantic-core"]
SEMANTIC_CORE_BASE = (
    "https://schemas.agent-ix.org/semantic-core/" f"{SEMANTIC_CORE_VERSION}/"
)
RELATION_CARRIER_REF = (
    "https://schemas.agent-ix.org/semantic-core/0.5.0/RelationDecl.json"
)
RELATION_PROVIDER_REV = json.loads(
    (REPO_ROOT / "scripts" / "semantic-provider.json").read_text()
)["revision"]
RELATION_PROVIDER_CACHE = (
    REPO_ROOT / "node_modules" / ".cache" / "semantic-relation-provider.git"
)

QUIRE_MISSING = (
    "the Quire wheel exposing `extract_semantic` is not installed in this "
    "environment. Run `poetry install` (quire is a dev dependency from "
    "internal-pypi). The semantic tests fail rather than skip, because a "
    "skipped row is not coverage."
)


OBJECT_TYPES = (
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
)

MODEL_OF = {
    "domain": "Domain",
    "entity": "Entity",
    "value_object": "ValueObject",
    "aggregate_root": "AggregateRoot",
    "nested_entity": "NestedEntity",
    "repository": "Repository",
    "event": "Event",
    "state_machine": "StateMachine",
    "process": "Process",
    "enumeration": "Enumeration",
    "population": "Population",
    "variant_set": "VariantSet",
    "graph": "Graph",
    "schedule": "Schedule",
}

# FR-006: the model tables quire-rs extracts (its TABLE_SPECS column sets),
# and the locator of each object type that declares one.
TABLE_SPECS = {
    "values": ["Value", "Description"],
    "states": ["State", "Description"],
    "transitions": ["From", "To", "Trigger", "Guard", "Emits"],
    "steps": ["Step", "Kind", "Consumes", "Emits", "Description"],
    "members": ["Member", "Multiplicity"],
    "vocabulary": ["Term", "Description"],
    "population": ["Type"],
}

MODEL_TABLES = {
    "domain": {"vocabulary": ("vocabulary", "Ubiquitous Language")},
    "state_machine": {
        "states": ("states", "States"),
        "transitions": ("transitions", "Transitions"),
    },
    "process": {"steps": ("steps", "Workflow"), "states": ("states", "States")},
    "enumeration": {"values": ("values", "Values")},
    "population": {"population": ("population", "Members")},
}

SUPPORT_MODELS = (
    "IdentityField",
    "OccurrenceField",
    "OccurrenceTypeRef",
    "Term",
    "Transition",
    "ProcessStep",
    "StepKind",
    "PopulationMember",
    "VariantDecl",
    "ObjectFrontmatter",
)


#: FR-009: document ids may use separated hyphen segments. This is a
#: frontmatter contract; semantic-core Identifier and TypeRef stay unchanged.
OBJECT_ID_PATTERN = "^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$"


def load_manifest() -> dict[str, Any]:
    return yaml.safe_load(MANIFEST_PATH.read_text())


def module_base() -> str:
    """The version-less `$id` base."""
    return "https://schemas.agent-ix.org/agent-ix/spec-objects-business/"


def object_types() -> list[dict[str, Any]]:
    return load_manifest()["object_types"]


def object_type(name: str) -> dict[str, Any]:
    return next(ot for ot in object_types() if ot["name"] == name)


def locators(ot: dict[str, Any]) -> dict[str, dict[str, Any]]:
    body = ot.get("body_extraction") or {}
    declared = ((body.get("yield_pattern") or {}).get("match")) or {}
    return {
        key: value[0] if isinstance(value, list) else value
        for key, value in declared.items()
    }


def frontmatter(markdown: str) -> dict[str, Any]:
    match = re.match(r"---\n(.*?)\n---\n", markdown, re.DOTALL)
    assert match, "document has no frontmatter"
    return yaml.safe_load(match.group(1))


def semantic_target_value(target: str | dict[str, Any]) -> str:
    """Return the URI from either the legacy string or typed SemanticId shape."""
    return target.get("value", "") if isinstance(target, dict) else target


def require_quire():
    """Import quire, or fail the test naming the provisioning path."""
    try:
        import quire
    except ImportError as error:
        pytest.fail(f"{QUIRE_MISSING} (import error: {error})")
    if not hasattr(quire, "extract_semantic"):
        pytest.fail(
            f"`extract_semantic` is missing from the installed quire: {QUIRE_MISSING}"
        )
    return quire


@pytest.fixture(scope="session")
def quire_engine():
    return require_quire()


@pytest.fixture(scope="session")
def manifest() -> dict[str, Any]:
    return load_manifest()


@pytest.fixture(scope="session")
def semantic_block(manifest: dict[str, Any]) -> dict[str, Any]:
    return manifest["semantic"]


@pytest.fixture(scope="session")
def semantic_module(semantic_block: dict[str, Any]) -> dict[str, Any]:
    """The `module` block `extract_semantic` takes, derived from the manifest."""
    return {
        "contractVersion": semantic_block["contract_version"],
        "package": semantic_block["package"],
        "exports": semantic_block["exports"],
        "imports": semantic_block["imports"],
        "importTypes": semantic_block["import_types"],
        "compatibilityPosture": semantic_block["compatibility_posture"],
        "legacyForms": semantic_block["legacy_forms"],
        "mappings": semantic_block["mappings"],
    }


@pytest.fixture(scope="session")
def skeletons() -> list[pathlib.Path]:
    return sorted(SKELETONS_DIR.glob("*.md"))


def operation_names(text: str) -> list[str]:
    """The `### <name>` headings under a document's `## Operations` section."""
    names: list[str] = []
    in_operations = False
    for line in text.splitlines():
        if line.startswith("## "):
            in_operations = line[3:].strip() == "Operations"
        elif in_operations and line.startswith("### "):
            names.append(line[4:].strip())
    return names


@pytest.fixture(scope="session")
def bundle_index(semantic_block: dict[str, Any]) -> dict[str, Any]:
    """A bundle index built from the skeleton frontmatter (FR-005-AC-3)."""
    objects: list[dict[str, Any]] = []
    enumerations: list[dict[str, Any]] = []
    artifacts: list[dict[str, Any]] = []
    seen: set[str] = set()
    for path in sorted(SKELETONS_DIR.glob("*.md")):
        front = frontmatter(path.read_text())
        if front["id"] in seen:
            continue
        seen.add(front["id"])
        entry = {"id": front["id"], "names": [front["id"], front["title"]]}
        objects.append(entry)
        if front["object"] == "enumeration":
            enumerations.append(entry)
        artifacts.append(
            {
                "id": front["id"],
                "object": front["object"],
                "operations": operation_names(path.read_text()),
            }
        )
    return {
        "package": semantic_block["package"],
        "objects": objects,
        "enumerations": enumerations,
        "artifacts": artifacts,
        "imports": {},
    }


@pytest.fixture(scope="session")
def role_import_bundle(bundle_index: dict[str, Any]) -> dict[str, Any]:
    """The skeleton bundle index plus the imported `RoleSpec` `ROLE` of
    `agent-ix/spec-artifacts-process` that a process step receiver (FR-013)
    and a schedule owner (FR-014) name."""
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


@pytest.fixture(scope="session")
def relation_provider_schemas():
    """Read the embedded carrier's resources and shared grammar at its pin."""
    if not RELATION_PROVIDER_CACHE.is_dir():
        pytest.fail("Missing relationship schema cache. Run `make semantic-install`.")
    directories = {
        "relation-carrier/generated/json-schema": (
            "RelationDecl.json",
            "RelationSourceSpan.json",
        ),
        "generated/json-schema": (
            "EdgeCategory.json",
            "Identifier.json",
            "Multiplicity.json",
            "SemanticId.json",
        ),
    }
    schemas = []
    for directory, names in directories.items():
        for name in names:
            source = (
                f"{RELATION_PROVIDER_REV}:packages/semantic-core/{directory}/{name}"
            )
            try:
                content = subprocess.check_output(
                    ["git", "-C", str(RELATION_PROVIDER_CACHE), "show", source],
                    stderr=subprocess.PIPE,
                )
            except subprocess.CalledProcessError as error:
                pytest.fail(f"Could not read {source}: {error.stderr.decode().strip()}")
            schemas.append(json.loads(content))
    return schemas


@pytest.fixture(scope="session")
def schema_resources(relation_provider_schemas):
    """Resolve shipped, npm-pinned and provider resources without a network."""
    from referencing import Registry, Resource

    if not SEMANTIC_CORE_DIR.is_dir():
        pytest.fail(
            "@agent-ix/semantic-core is not installed, so `$ref`s to the grammar "
            "cannot resolve. Run `make semantic-install`."
        )
    resources = []
    for path in sorted(SCHEMAS_DIR.glob("*.json")):
        schema = json.loads(path.read_text())
        resources.append((schema["$id"], Resource.from_contents(schema)))
    for path in sorted(SEMANTIC_CORE_DIR.glob("*.json")):
        schema = json.loads(path.read_text())
        uri = schema.get("$id") or f"{SEMANTIC_CORE_BASE}{path.name}"
        resources.append((uri, Resource.from_contents(schema)))
    resources.extend(
        (schema["$id"], Resource.from_contents(schema))
        for schema in relation_provider_schemas
    )
    return Registry().with_resources(resources)


@pytest.fixture(scope="session")
def schema_registry(schema_resources):
    """A 2020-12 validator factory for Business object models."""

    def validator_for(model: str):
        from jsonschema import Draft202012Validator

        schema = json.loads((SCHEMAS_DIR / f"{model}.json").read_text())
        return Draft202012Validator(schema, registry=schema_resources)

    return validator_for
