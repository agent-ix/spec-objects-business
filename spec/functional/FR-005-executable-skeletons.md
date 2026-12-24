---
id: FR-005
title: "Make every template an executable typed fixture"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-071"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-072"
    type: "depends_on"
---
# FR-005: Make every template an executable typed fixture

## Description

Every template under `spec_objects_business/templates/` SHALL author its
declarations in the quoin FR-071/FR-072 Markdown forms (typed `## Properties`
table by default, `## Invariants` clause fences, `## Operations`
subsections) and validate through Quire against this module, accompanied by
negative fixtures that fail for a named reason, so that the templates are the
module's executable positive fixtures and the negatives pin what the schemas
refuse.

## Inputs

- The rewritten templates `templates/<type>.md` (one per object type) and the
  alternate-form templates `templates/entity.sysml.md`,
  `templates/aggregate_root.sysml.md`, `templates/value_object.sysml.md`.
- The fixture corpus `tests/fixtures/`: `valid/` holds every table template
  unchanged plus synthetic positive documents; each `invalid/<case>/` holds the
  documents it changes or adds and an `expected-diagnostic.txt` naming the
  diagnostics they must raise.
- The Quire CLI 0.57.0 and the upstream modules the corpus loads, pinned in
  `tools/package.json` (see Behavior).

## Outputs

- A validation result per template with no error and no `semantic.record-invalid`.
- A semantic record per template whose `fields`, `clauses`, and `operations`
  availability match the type's required set.

## Behavior

- Each template with a `fields` requirement (`entity`, `nested_entity`, `value_object`, `aggregate_root`, `event`, `process`) SHALL author `## Properties` as one table with the header exactly `Field | Type | Multiplicity | Constraints`.
- Where the `state_machine` template declares context fields, it SHALL use the same typed table.
- The `entity`, `aggregate_root`, and `value_object` alternate templates SHALL author the same declarations as one ```` ```sysml ```` fence of `attribute <name> : <Type>[<mult>] { <constraints> }` and `ref item <name> : <Type>[<mult>]` lines.
- Each alternate template SHALL declare the same fields as its table template, under that template's frontmatter `id` and `title`; the module therefore ships two files under one id by intent, and the identity of their extracted `FieldDecl[]` is the obligation FR-005-AC-2 tests.
- Exactly seven templates (`entity`, `nested_entity`, `value_object`, `aggregate_root`, `event`, `state_machine`, `process`) SHALL author `## Invariants` with one `### <clauseId>` per clause, each owning exactly one ```` ```filament ```` fence whose body is a Filament expression over `self`.
- The `domain`, `repository`, `enumeration`, `population`, `variant_set`, and `graph` templates SHALL carry no `## Invariants` section.
- Every template clause SHALL be a valid Filament expression by the FR-006 clause rules.
- Both Order templates SHALL declare `lines` with optional presence and multiplicity `0..*`. Their placed-order invariant SHALL require a present, non-empty collection in the Placed, Paid, Shipped, and Delivered states. Draft permits absent and empty lines.
- Each template's frontmatter SHALL carry `object: <type name>` beside `type: <type name>`, because Quire runs the semantic layer (extraction and record validation) on the `object:` archetype of a document; a template without it validates its headings only.
- The manifest SHALL gain a `required: false` `section_body` locator for every `## Properties`, `## Invariants`, and `## Operations` section a template introduces, so the section is asserted by the manifest and remains optional for existing artifacts.
- Each template whose type requires `operations` (`repository`, `state_machine`) SHALL author `## Operations` with one `### <name>` per operation, an optional `| Param | Type | Multiplicity | Constraints |` table, a `Returns:` line where the operation returns a value, and optional `Pre:`/`Post:` lines that, when present, name clause ids declared in the same artifact (the `repository` template declares no clauses and so writes none).
- Where `entity`, `aggregate_root`, `value_object`, or `process` declares operations, it SHALL use the same `## Operations` form.
- Every template `title` SHALL be an `Identifier` (`^[A-Za-z_][A-Za-z0-9_]*$`), distinct across all templates and outside the `KernelScalar` names, so a `Type` cell can name it.
- Every `Type` cell that names another template SHALL use that template's `title`, so that under a bundle index built from the templates every non-kernel token resolves to `ix://agent-ix/spec-objects-business/type/<Title>` with no `semantic.unresolved-type` finding.
- Every template SHALL keep every H2 heading whose manifest locator is `required: true` for its type.
- No template SHALL carry an H2 heading the manifest does not assert.
- The `domain`, `event`, and `nested_entity` templates SHALL keep their kernel sections (`## Bounded Context`, the `## Schema` JSON fence, `## Parent`) with the heading and fence language the manifest asserts.
- The `population`, `enumeration`, `domain`, `state_machine`, and `process` templates SHALL author their model sections (`## Members`, `## Values`, `## Ubiquitous Language`, `## States`, `## Transitions`, `## Workflow`) as the FR-006 model tables. Both `aggregate_root` templates SHALL declare the same composite `## Relationships` rows under FR-007.
- Where a typed section and a kernel section describe the same declarations (the event `## Schema` fence and its `## Properties` table), the typed section SHALL be the authority and the kernel section a derived, human-facing view.
- Each invalid case SHALL fail `quire validate --okf --strict` over the corpus with a finding on its own document that carries every line of its `expected-diagnostic.txt`, covering at least: a value object with an identity row (`semantic.record-invalid`), an entity without an identity row (`semantic.record-invalid`), an event without a `Timestamp` row (`semantic.record-invalid`), a domain with a `## Properties` table (`semantic.record-invalid`), a repository whose `## Operations` declares no operation (`semantic.record-invalid`), a `## Properties` section carrying both a table and a fence (`semantic.properties-both-forms`), an operation whose `Post:` names an undeclared clause (`semantic.dangling-clause-ref`), and a `Type` token that is not an `Identifier` (`semantic.invalid-type-token`); the last three re-check the engine's published diagnostics under this module's schemas rather than re-specify them.
- The module SHALL pin `@agent-ix/quire-cli` and the upstream modules the corpus loads to exact versions in `tools/package.json`, installed from the public npm registry by `make modules`; that package is test-only and never packed.
- The tests SHALL be Rust, run with `cargo test` from a test-only Cargo package that is never published. If the pinned Quire CLI is absent, every test SHALL fail — not skip — naming `make modules`, so that no matrix row can pass or be reported green without the engine under test (amended 2026-12-20: the Python `quire` wheel from `internal-pypi` and the pytest suite were removed).

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-005-CON-1 | The module SHALL keep the templates and negatives in this repository only, editing no corpus repository and no vendored quoin/quire fixture. | Boundary | Inspection |
| FR-005-CON-2 | A template SHALL carry one Properties form; the alternate form is a separate file, never a second block in the same artifact. | Integrity | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | Every table template, held unchanged in the valid corpus, passes `quire validate --okf --strict`, and each of the three alternate templates passes it in place of its table form (amended 2026-12-20: was the Python `validate_document`). | Test |
| FR-005-AC-2 | For `entity`, `aggregate_root`, and `value_object`, the table and `sysml` templates extract to identical normalized `fields` with `fieldsForm` `table` and `fence` respectively. Both aggregate forms extract `lines` with multiplicity `0..*` and optional presence. | Test |
| FR-005-AC-3 | Under a bundle index built from the template frontmatter, every template extracts with zero `error` diagnostics and zero `semantic.unresolved-type` findings, and every non-kernel `type.target` starts with `ix://agent-ix/spec-objects-business/type/`. | Test |
| FR-005-AC-8 | Every template `title` matches the `Identifier` pattern, is unique across the templates, and is not a `KernelScalar` name; every template frontmatter carries `object` equal to `type`. | Test |
| FR-005-AC-4 | Each template's `availability` states match its type: `fields` `available` for `entity`, `nested_entity`, `value_object`, `aggregate_root`, `event`, `process`, and `state_machine`; `operations` `available` for `repository` and `state_machine`; `clauses` `available` for the seven Invariants-bearing types; `not_applicable` for every other kind. | Test |
| FR-005-AC-5 | Every invalid case fails strict validation with the diagnostics its `expected-diagnostic.txt` names, and at least the eight cases listed in Behavior are present. | Test |
| FR-005-AC-6 | Every template's H2 set equals a subset of the headings the manifest asserts for its type and includes every `required: true` heading. | Test |
| FR-005-AC-7 | The template for each type has no placeholder token and every asserted section body is non-empty. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-role-schemas.md); quoin FR-071/FR-072 (`ix://agent-ix/quoin/FR-071`, `ix://agent-ix/quoin/FR-072`); quire-rs FR-070/FR-071/FR-072
- **Upstream (unpinned neighbour contract)**: the `semantic.record-invalid` diagnostic this requirement's Outputs and FR-005-AC-1 depend on exists in quire-rs source but in no quire-rs acceptance criterion; `agent-ix/quire-rs#391` is where that record-validation contract, and the code naming it, are being settled.
- **Downstream**: `agent-ix/quire-contract-ir#52` and `agent-ix/filament-core-data#36` consume the templates read-only
