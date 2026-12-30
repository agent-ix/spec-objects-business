---
id: FR-024
title: "Say which processes cannot stop"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-009"
    type: "refines"
  - target: "ix://agent-ix/spec-objects-governance/FR-013"
    type: "references"
---
# FR-024: Say which processes cannot stop

Tracked by Linear PLAT-3282.

## Description

A system can state its criticality. The process that people carry out with it
cannot, so nothing says which work has to go on while the systems are down.

The module SHALL let a `process` state its criticality, and SHALL report a
critical process that no recovery plan keeps going.

## Behavior

- A `process` MAY carry the frontmatter key `criticality` with `low`, `medium`,
  `high` or `critical`, the values that a governed asset takes.
- The relationship `continues` goes from a recovery plan to the process that it
  keeps going. `agent-ix/spec-objects-operational` FR-017 declares it on the
  `runbook` type, with the sections that say how.
- For each process with `criticality: critical`, the module SHALL report
  `critical-process-without-workaround` when no record with
  `plan_form: recovery_plan` continues it. A `recovery_draft` does not count.
- The module SHALL NOT derive a criticality, and SHALL NOT say that a plan is
  good enough.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-024-CON-1 | A process without the key, and a repository without `spec-objects-operational`, SHALL validate unchanged. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-024-AC-1 | A process with each of the four values validates. | Test |
| FR-024-AC-2 | Another value is refused. | Test |
| FR-024-AC-3 | A critical process that no complete recovery plan continues is reported, also when a draft does. One that a complete plan continues is not, and neither is a process of another criticality. | Test |

## Dependencies

- **Values**: [FR-013](ix://agent-ix/spec-objects-governance/FR-013) declares the same values for a governed asset.
- **Downstream**: `agent-ix/spec-objects-operational` FR-017 declares the plan and its sections.
