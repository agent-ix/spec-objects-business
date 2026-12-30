---
id: FR-017
title: "Let compliance records of other modules name a process"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-015"
    type: "depends_on"
---
# FR-017: Let compliance records of other modules name a process

## Description

A risk, an audit finding or an incident is often about a process: a step nobody
checks, or a run that stopped. Those records belong to other modules, which
cannot list the types of every module and name what a record can be about by the
role `assessable`. The module SHALL give that role to `process`.

## Behavior

- The manifest SHALL declare the role `assessable`: a record that a control,
  policy, risk, incident or exception can be about. A module that uses the role
  declares it with the same body.
- `process` SHALL carry the role, beside `measurable`. No other type of this
  module SHALL carry it.
- The manifest SHALL name no type of the modules that link to a process this
  way.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-017-AC-1 | The manifest declares `assessable`, and `process` alone carries it. | Test |
| FR-017-AC-2 | Existing process documents validate unchanged, and the module loads with its declared dependencies and no unknown role. | Test |
| FR-017-AC-3 | A record of another module that references by the role can name a process and cannot name a domain. | Test |

## Dependencies

- **Downstream**: a module whose records name an assessable record checks that a
  link to a `process` validates.
