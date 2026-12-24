---
id: FR-015
title: "Name who answers for a process, what starts it and what it uses"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-020"
    type: "depends_on"
---
# FR-015: Name who answers for a process, what starts it and what it uses

## Description

A step's receiver (FR-013) says who takes one step. The module SHALL also let a
`process` say who answers for the whole process, which systems it uses, what
starts a run, and how someone new shows that they can run it.

## Behavior

- A process MAY author these `## Relationships` rows:

  | Verb | Category | Target | Meaning |
  |------|----------|--------|---------|
  | `accountable_to` | governance | `RoleSpec` | The role that answers for the process |
  | `uses` | dependency | `governed_asset` | A system, tool or machine the process uses |

- A process MAY author these prose sections:

  | Heading | Extracted as | Meaning |
  |---------|--------------|---------|
  | `Trigger` | `trigger` | What starts a run |
  | `Hand-off test` | `handoff_test` | What someone new must be able to do before the process is theirs |

- A process SHOULD name one accountable role and SHALL NOT name more than one.
  The process record admits `relations` and counts the `accountable_to` rows.
- A process SHALL NOT repeat its measures. A measure names the process it
  measures.
- When the receiver of a step depends on the run, such as the team under
  review, the `Receiver` cell SHALL stay empty and the step's `Description`
  SHALL say who receives it (FR-013).

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-015-CON-1 | Both links and both sections SHALL be optional, and existing process documents SHALL validate unchanged. | Compatibility | Test |
| FR-015-CON-2 | `governed_asset` is declared by `agent-ix/spec-objects-governance`, which builds on this module, so the manifest SHALL name the target type and SHALL NOT import it. | Design | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-015-AC-1 | A process with an `accountable_to` role, a trigger and a hand-off test validates, and extraction returns each part. | Test |
| FR-015-AC-2 | An `accountable_to` row whose target is not a `RoleSpec`, or does not exist, is refused, and so is a second `accountable_to` row. | Test |
| FR-015-AC-3 | A `uses` row whose target is not a `governed_asset` is refused. | Test |
| FR-015-AC-4 | A process with none of these parts validates unchanged. | Test |

## Dependencies

- **Role definition**: [FR-020](ix://agent-ix/spec-artifacts-process/FR-020) declares the `RoleSpec` artifact type.
- **System definition**: `governed_asset` from `agent-ix/spec-objects-governance`.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the `## Relationships` table.
