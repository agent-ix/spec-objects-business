---
id: FR-019
title: "State the class of data a field holds"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-018"
    type: "depends_on"
---
# FR-019: State the class of data a field holds

## Description

An entity often holds a few fields of personal data among many that are not.
A `data_classification` can classify a whole entity, which says too much about
the other fields, and a value object, a nested entity or an event could not be
classified at all.

The module SHALL let a field of a type with typed `## Properties` name the
classes of the data it holds.

## Behavior

- The manifest `semantic.mappings` SHALL include `field-links` (quire-rs
  FR-075, CR-002).
- The `allowed_links` of `entity`, `value_object`, `aggregate_root`,
  `nested_entity` and `event` SHALL admit `carries` with a
  `data_classification` target.
- A typed `## Properties` table of those types MAY have a `Carries` column. A
  cell names the `data_classification` ids of the field, separated by commas.
  An empty cell states nothing: the module SHALL NOT read it as a field
  without sensitive data.
- Quire SHALL carry the ids on the field, as `model.fieldFeatures[].links`,
  and read each as a `carries` edge of the document.
- The class of one field SHALL NOT become a class of the record that holds it,
  and a class of the record SHALL NOT become a class of its fields.
- An `event` keeps `value_object` and `entity` as targets of `carries`, for the
  type of its payload. So its column also admits their ids.
- The mapping opens a column for each verb of a type's `allowed_links`, not only
  for `Carries`. A link in such a column concerns its field. It is no
  `## Relationships` row, so the limit of one accountable role (FR-018-AC-3)
  does not count it.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-019-CON-1 | The module SHALL accept a `## Properties` table without the column, with the same record as before. | Compatibility | Test |
| FR-019-CON-2 | The module SHALL NOT require `agent-ix/spec-objects-security`. Without it, strict validation reports the type of a `data_classification` document as unknown, at that document, and accepts the cells that name the document. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-019-AC-1 | An entity whose `email` row names a class and whose other rows name none validates, and extraction returns the class on `email` alone. | Test |
| FR-019-AC-2 | A value object, an aggregate root, a nested entity and an event each accept the column. | Test |
| FR-019-AC-3 | A `Carries` cell that names no artifact is refused at its row, and so is one that names an artifact that is no `data_classification`, except the payload types of an event. | Test |
| FR-019-AC-4 | An `Accountable To` column names a role for one field beside the row of the entity's own role, and both are kept. | Test |

## Dependencies

- **Column grammar**: `agent-ix/quire-rs` FR-075, CR-002. An engine without it refuses the column.
- **Classes**: `agent-ix/spec-objects-security` declares `data_classification`.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the verbs.
