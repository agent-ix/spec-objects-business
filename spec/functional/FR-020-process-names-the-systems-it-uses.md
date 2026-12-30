---
id: FR-020
title: "Name the systems, pipelines and connections a process uses"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-013"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-015"
    type: "extends"
---
# FR-020: Name the systems, pipelines and connections a process uses

## Description

A process relies on systems, and someone who changes or stops a system has to
know which processes stop with it. The module SHALL let a `process`, and one
step of it, name the systems, data pipelines and system connections it uses.

## Behavior

- A process MAY author `## Relationships` rows with the verb `uses`, one row for
  each record it relies on:

  | Verb | Category | Targets |
  |------|----------|---------|
  | `uses` | dependency | `governed_asset`, `data_pipeline`, `system_connection` |

- The targets are types of other modules. The manifest names them and SHALL
  declare no dependency on those modules.
- The `Steps` table SHALL admit an optional `Uses` column after `Receiver` and
  before `Description`. A cell holds one `SemanticId` of a type in the list. A
  step that relies on two records names the second in the process's rows, or is
  written as two steps.
- An empty `Uses` cell states nothing.
- The `Workflow` table SHALL keep its five columns, as FR-013 keeps them for the
  receiver. A process whose steps name what they use has a `Steps` table.
- Extraction SHALL return the target as `uses` of the `ProcessStep`.
- A row and a cell state different facts. The rows say what the process relies
  on, and are the links to follow from a system to its processes. The cell says
  at which step. A process SHOULD have a row for each record its steps name.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-020-CON-1 | The module SHALL load without the modules that declare the three targets. | Compatibility | Test |
| FR-020-CON-2 | The rows and the column SHALL be optional. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-020-AC-1 | A process with a `Workflow` table and `uses` rows to a system, a second system, a data pipeline and a system connection validates. | Test |
| FR-020-AC-2 | A `uses` row to a record of any other type is refused, and so is a `Uses` cell that names a record of another type or none. | Test |
| FR-020-AC-3 | A `Steps` table with a receiver and with a system, a data pipeline and a system connection in `Uses` validates, and extraction returns each on its step and none on a step with an empty cell. | Test |
| FR-020-AC-4 | A `Uses` cell with two records and a `Workflow` table with a `Uses` column are refused. | Test |
| FR-020-AC-5 | A query from a system returns every process with a `uses` row to it, and a query from a data pipeline does too. | Test |

## Dependencies

- **Step references**: [FR-013](./FR-013-step-receiver-role-reference.md) states how a step cell is read and checked.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the `## Relationships` table.
- **Targets**: the modules that declare `governed_asset`, `data_pipeline` and `system_connection`.
