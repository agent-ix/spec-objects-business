---
id: FR-006
title: "Declare every object-type model table in the manifest"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-005"
    type: "refines"
  - target: "ix://agent-ix/quire-rs/FR-075"
    type: "depends_on"
---
# FR-006: Declare every object-type model table in the manifest

## Description

The manifest SHALL declare, as a `table_row` locator, every object-type model
table Quire extracts for this module's types (population, values, states,
transitions, steps, vocabulary), and the templates SHALL author those
sections as exactly those tables, with every clause a valid Filament expression,
so that the domain model is declared in spec artifacts typed by this module's
object types and Quire extracts it as the manifest directs, refusing every
form the manifest does not declare.

## Inputs

- The quire-rs FR-075 model-table column sets, each first column the entry
  key: `Type`, `Value | Description`, `State | Description`,
  `From | To | Trigger | Guard | Emits`,
  `Step | Kind | Consumes | Emits | Description`,
  `Term | Description`.
- The manifest `semantic.mappings` tokens of FR-003.
- The Filament expression grammar: QSpec `proposals/quire-v1/shared-grammar.md`
  and `proposals/state-core/profile.md`.
- The Quire CLI FR-005 Inputs names.

## Outputs

- One `table_row` locator per model table in `manifest.yaml`.
- A `specializes` entry in the manifest `edge_types`.
- A semantic record per template whose `model` carries one entry per table row
  and whose `availability.model` is `available`.
- Positive and negative fixtures under `tests/fixtures/positive/` and
  `tests/fixtures/negative/`.

## Behavior

- The manifest SHALL declare these model-table locators, each `from: table_row` with `under_section` the heading below, `assert.min_rows: 1`, `assert.columns` the column set of its table, and `assert.optional_columns` the optional columns below:

  | Object type | Locator | Section | Columns | Optional columns | Required |
  |---|---|---|---|---|---|
  | `population` | `population` | `Members` | `Type` | none | true |
  | `enumeration` | `values` | `Values` | `Value, Description` | `Description` | true |
  | `domain` | `vocabulary` | `Ubiquitous Language` | `Term, Description` | `Description` | false |
  | `state_machine` | `states` | `States` | `State, Description` | `Description` | true |
  | `state_machine` | `transitions` | `Transitions` | `From, To, Trigger, Guard, Emits` | `Guard, Emits` | true |
  | `process` | `steps` | `Workflow` (legacy) or `Steps` (receiver, used record) | `Step, Kind, Consumes, Emits, Description` or `Step, Kind, Consumes, Emits, Receiver, Uses, Description` | `Consumes, Emits, Description` or `Consumes, Emits, Receiver, Uses, Description` | true |
  | `process` | `states` | `States` | `State, Description` | `Description` | false |

- Until the FR-035 module-manifest schema admits `assert.optional_columns` (`agent-ix/filament-core-service#31`), the manifest SHALL list every column in `assert.columns` and declare no `optional_columns`; an author leaves an optional value unset with an empty cell.
- Each model table SHALL own its own `##` section.
- A `population` member's `Type` SHALL name a declaration, and each `Type` SHALL appear once; a repeated `Type` is refused with `semantic.duplicate-model-entry`. The population's single `extent`, `closed` or `open`, is authored as the required frontmatter field `extent`; the engine reads it with the `population` table locator and refuses a missing or invalid value with `semantic.invalid-model-cell`. A `Type | Extent` table is refused with `semantic.feature-not-extractable`.
- A `state_machine` transition's `From` and `To` SHALL name rows of its `## States` table, its `Trigger` SHALL name an operation of the same artifact, and its `Guard`, when present, SHALL name an invariant clause of the same artifact or hold an inline Filament expression.
- A `process` step's `Kind` SHALL be one of `command`, `event`, `decision`, `compensation`, `wait`.
- A process `Receiver` cell, when present, SHALL be an optional `SemanticId` as defined by [FR-013](./FR-013-step-receiver-role-reference.md), and a `Uses` cell one as defined by [FR-020](./FR-020-process-names-the-systems-it-uses.md).
- Every name in an `Emits` or `Consumes` cell and on a `Creates:` line SHALL name a declaration of the template bundle, and a `Deletes:` line SHALL name the declaration whose instance is deleted, never a field.
- A section that owns a model table SHALL hold only that table and prose; a diagram, fence, or list there is refused with `semantic.feature-not-extractable`.
- If a table with a model-table header appears under a section this manifest does not declare for the artifact's type, then Quire SHALL refuse it with `semantic.feature-not-extractable`.
- Every template and fixture clause SHALL be a valid Filament expression over the fields declared in its artifact, with a name that states what the expression checks. `present()` takes an `Option` value, including an optional collection. A clause SHALL establish presence before unwrapping an optional field with `value()`.
- The stock Order and OrderLifecycle clauses SHALL qualify enumeration cases as `domain_001::enumeration_001::<Case>` under Filament Specification FR-470. The qualifiers are the owning namespace and enumeration artifact IDs.
- An invariant SHALL hold in every state the model allows. A condition that holds only on some transitions belongs to that transition's `Guard` or its operation's `Pre:`; stating it there as an inline Filament expression is carried opaquely (`guardExpression`, `operationExpressions`). A `Guard` or `Pre:` line that names an invariant is always true, and the declared-model positive fixture uses one only to exercise extraction.
- The declared-model positive fixture SHALL exercise every FR-003 mapping token beyond the Properties forms: a `specializes` relationship, `abstract: true`, `Presence`, `Subsets`, and `Redefines` columns, and `Pre:`, `Post:`, `Modifies:`, `Creates:`, and `Deletes:` operation lines.
- The manifest SHALL declare `specializes` in its `edge_types` with category `structural` and inverse `generalizes`, and every object type that carries fields SHALL admit a `specializes` link to its own type in `allowed_links`, so a declared generalization is a known, allowed edge.
- Each negative fixture SHALL name its `expect:` code and fail for that reason: an enumeration `## Values` list, a state-machine `## States` diagram, a process `## States` list, a transition naming an unknown state, a transition naming an unknown trigger, a transition guard naming no clause, a step with an unknown kind, a duplicate vocabulary term, a duplicate population member type, a model table under a section the type does not declare, and a `Presence` cell that is neither `required` nor `optional`. FR-010 governs an obsolete aggregate `## Members` table.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-006-CON-1 | Each model-table locator SHALL declare its optional columns as the manifest facet `assert.optional_columns`. Blocked on `agent-ix/filament-core-service#31`. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-006-AC-1 | The `table_row` locators whose first `assert.columns` entry is a model-table key are exactly the seven in Behavior, with the listed section, `required` flag, `min_rows: 1`, and every column belonging to that table; the process `steps` locator accepts the legacy `Workflow` form and typed `Steps` form defined by FR-013. | Test |
| FR-006-AC-2 | The `population`, `enumeration`, `domain`, `state_machine`, and `process` templates extract with `availability.model` `available`, no error, no `semantic.feature-not-extractable`, and one model entry per table row, in row order, keyed by the table's first column. The OrderLifecycle `place` transition from Draft to Placed extracts the qualified OrderPlaced artifact ID in `emits`. | Test |
| FR-006-AC-3 | The declared-model positive fixture validates, and its record carries the `specializes` target, `abstract: true`, the `Presence`, `Subsets`, and `Redefines` cells, one operation frame with its `Pre:`, `Post:`, `Modifies:`, `Creates:`, and `Deletes:` lines, and the transition guard and emitted event; its `current_state` is typed by the `ReturnStatus` enumeration fixture whose values equal its `## States` rows. | Test |
| FR-006-AC-4 | Each of the eleven negative fixtures in Behavior fails strict corpus validation with a finding carrying its expected diagnostic, and every model table has at least one. | Test |
| FR-006-AC-5 | No template carries an `ocl` fence or a `mermaid` fence outside the domain ERD, and every operation contract line is a `Pre:` or `Post:` line; every extracted template clause has language `filament` and no `semantic.clause-language-unchecked` advisory. | Test |
| FR-006-AC-6 | The population positive fixture validates and extracts one population member per `## Members` row, in row order, with its type, and the population's one frontmatter `extent`; the duplicate-type negative fixture is refused with `semantic.duplicate-model-entry`, and a `Type \| Extent` population table is refused with `semantic.feature-not-extractable`. | Test |
| FR-006-AC-7 | The manifest `edge_types` declares `specializes` with category `structural` and inverse `generalizes`, and every field-bearing object type admits `specializes` in `allowed_links`. | Test |
| FR-006-AC-8 | Every template and fixture `filament` fence is a valid Filament expression by the rules in Behavior, and every `Emits`, `Consumes`, `Creates:`, and `Deletes:` name resolves. | Inspection |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md); quire-rs FR-071 (clauses and operation contracts) and FR-075 (model features); `@agent-ix/semantic-core`; `agent-ix/filament-core-service#31` (optional columns), `agent-ix/quire-rs#433` (inline guard expressions), `agent-ix/quire-specification#84` (fence model alias)
- **Downstream**: [FR-005](./FR-005-executable-skeletons.md)
