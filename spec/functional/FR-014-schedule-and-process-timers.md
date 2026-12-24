---
id: FR-014
title: "Declare schedules and process timers with typed timing values"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-010"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-020"
    type: "depends_on"
---
# FR-014: Declare schedules and process timers with typed timing values

## Description

The module SHALL export a `schedule` object type that states the timing
intent of one business process: when it is due, what it is expected to
produce, and what happens when it is late. The schema SHALL enforce each
timing value's type and the rules that tie the values to the time basis.
A `process` SHALL accept an optional `## Timers` table of BPMN timer
definitions. A process without that table SHALL validate unchanged.

## Behavior

- A schedule SHALL author each typed value as one inline-code value under its
  own heading, which record-sections maps to a record key:

  | Heading | Record key | Type | Required |
  |---------|------------|------|----------|
  | `Time Basis` | `time_basis` | `local-recurrence`, `elapsed-from-event` or `business-day-rule` | yes |
  | `RRule` | `rrule` | RFC 5545 recurrence rule (`FREQ=...`, optional `RRULE:` prefix) | no |
  | `Time Zone` | `time_zone` | IANA zone name, such as `Europe/Paris` | no |
  | `Elapsed` | `elapsed` | ISO 8601 duration, such as `PT4H` | no |
  | `Expected Output` | `expected_output` | non-empty string | yes |
  | `On Delay` | `on_delay` | non-empty string | yes |

- A schedule SHALL author its links as `## Relationships` rows (FR-007) with
  these verbs:

  | Verb | Category | Target | Count |
  |------|----------|--------|-------|
  | `schedules_process` | behavioral | `process` | exactly 1 |
  | `owned_by_role` | governance | `RoleSpec` of `agent-ix/spec-artifacts-process` | exactly 1 |
  | `anchored_on` | behavioral | `event` | 0 or 1 |

- A `local-recurrence` schedule SHALL declare `rrule` and `time_zone`.
- An `elapsed-from-event` schedule SHALL declare an `anchored_on` relation and
  an `elapsed` duration greater than zero.
- These rules are schema rules on `Schedule.json`, so the engine reports a
  breach as `semantic.record-invalid`. No clause fence is needed.
- A schedule SHALL NOT record whether a run happened, who ran it, or its
  result. That state belongs to the tool that runs the process.
- A process MAY add a `## Timers` table with the columns `Step | Kind | Value`.
  Each row SHALL lower to one `timers` entry, in row order. `Kind` SHALL be
  `timeDate`, `timeDuration` or `timeCycle`, and `Value` SHALL be an ISO 8601
  date-time, duration or repeating interval (`R[n]/...`) to match.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-014-CON-1 | The schedule invariants SHALL be JSON Schema rules in `Schedule.json`, not clause fences, so any engine that applies the data schema enforces them. | Design | Test |
| FR-014-CON-2 | `timers` SHALL be optional on `Process.json`, and existing process documents without `## Timers` SHALL validate unchanged. | Compatibility | Test |
| FR-014-CON-3 | The `owned_by_role` target SHALL resolve through the bundle's import of `agent-ix/spec-artifacts-process`; this module SHALL NOT declare a role type of its own. | Design | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-014-AC-1 | The manifest exports `schedule` with `Schedule.json` as its data schema, declares the three edge types with their categories, limits each to its target type in `allowed_links`, and declares a `section_body` locator per typed value. | Test |
| FR-014-AC-2 | `Schedule.json` refuses a missing or invalid typed value, a spaced or unknown time basis, and an undeclared key. | Test |
| FR-014-AC-3 | `Schedule.json` refuses a missing or second `schedules_process`, a missing or second `owned_by_role`, a second `anchored_on`, a `local-recurrence` record without `rrule` or `time_zone`, and an `elapsed-from-event` record without an anchor or with a zero duration. | Test |
| FR-014-AC-4 | `Process.json` admits an optional `timers` list whose entries match their kind, and refuses an unknown kind, a value that does not match its kind, or an extra column. | Test |
| FR-014-AC-5 | The process locator reads `Timers` as an optional section, and a process without it validates unchanged. | Test |
| FR-014-AC-6 | The schedule template and the positive fixtures validate under strict validation, and the negative fixtures are refused as `semantic.record-invalid`. | Integration |

## Dependencies

- **Record keys**: [FR-010](./FR-010-record-key-owners.md) gives each record key one owner and one authored form.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the `## Relationships` table.
- **Role definition**: [FR-020](ix://agent-ix/spec-artifacts-process/FR-020) declares the `RoleSpec` artifact type.
- **Anchor event**: an `anchored_on` target is an `event`, whose occurrence field needs the PLAT-2214 marker fix to pass strict validation.
