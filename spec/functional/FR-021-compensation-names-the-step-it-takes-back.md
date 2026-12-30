---
id: FR-021
title: "Name the step that a compensation takes back"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-014"
    type: "depends_on"
---
# FR-021: Name the step that a compensation takes back

## Description

A step of kind `compensation` undoes what another step did, but its row says
only in words which one. The module SHALL let a `process` state which step each
compensation step takes back, so that a reader can see which steps have a way
back.

## Behavior

- A process MAY author a `## Compensations` section with one table,
  `Step | Undoes`. Each row names a step of kind `compensation` and the step it
  takes back.
- The table stands beside either form of the step table, `Workflow` or `Steps`,
  as `## Timers` does (FR-014).
- A compensation step that takes back several steps has a row for each. A step
  that several compensation steps take back has several rows.
- Extraction SHALL return the rows as `compensations` of the process record,
  each with `step` and `undoes`.
- Both cells SHALL hold a step name, an `Identifier`.
- The manifest SHALL declare a `row_names` check (quire-rs FR-110), severity
  `error`: each name in either column is a `Step` of the `Workflow` or `Steps`
  table of the same process.
- If a process has a row under `Compensations` and no step of kind
  `compensation`, then `Process.json` SHALL refuse it.
- No check reads the kind of the steps that a row names, or compares its cells. A
  row validates when its `Step` is of another kind than `compensation`, when it
  names one step in both cells, and when the step it takes back is itself a
  compensation. The author keeps these right.
- A process with a `## Compensations` section in prose stays valid with a warning
  that nothing is read from it. A list, or a table with other columns, is refused.
- A compensation step without a row stays valid. The module SHALL NOT read it as
  a step that takes back nothing.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-021-CON-1 | The section SHALL be optional beside step tables that keep their columns. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-021-AC-1 | A process with a `Workflow` table and one with a `Steps` table each validate with a `Compensations` table, and extraction returns each row in order, with two rows for a step that takes back two. | Test |
| FR-021-AC-2 | A row without `Undoes`, a cell that is no step name, a list in place of the table, and a `Compensations` table in a process without a compensation step are each refused. | Test |
| FR-021-AC-3 | A process with a compensation step and no `Compensations` section validates unchanged. One whose section is prose gets a warning, which strict validation fails. | Test |
| FR-021-AC-4 | A name under `Step` or `Undoes` that no step of the process has, or that differs from one in case only, is refused at its row. | Test |

## Dependencies

- **Steps**: [FR-006](./FR-006-model-table-locators.md) declares the step tables and the step kinds.
- **Side table**: [FR-014](./FR-014-schedule-and-process-timers.md) declares `## Timers`, read the same way.
- **Name check**: an engine with `agent-ix/quire-rs` FR-110. An engine without it refuses the manifest.
