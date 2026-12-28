---
id: FR-018
title: "Name who answers for an entity"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-015"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-020"
    type: "depends_on"
---
# FR-018: Name who answers for an entity

## Description

A process can name the role that answers for it (FR-015). An `entity` can stand
for a kind of information an organization keeps, and someone has to answer for
that too: what it means, who may change it and how long it is kept.

The module SHALL let an `entity` name that role with the same verb.

## Behavior

- An entity MAY author one `## Relationships` row with the verb
  `accountable_to` (category governance) and a `RoleSpec` target.
- `Entity.json` SHALL refuse a second `accountable_to` relation.
- The row names a role, not a person. The module SHALL NOT derive a permission
  from it.
- The module SHALL NOT add a confidentiality value to an entity. A
  `data_classification` of `agent-ix/spec-objects-security` classifies it,
  because an entity carries the `persistable` role. The document's own
  `classification` says who may read the record, not the information it
  describes.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-018-CON-1 | The module SHALL accept an entity document without the row. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-018-AC-1 | An entity with one `accountable_to` row to a `RoleSpec` validates, and extraction returns the role. | Test |
| FR-018-AC-2 | An `accountable_to` row whose target is not a `RoleSpec`, or does not exist, is refused. | Test |
| FR-018-AC-3 | An entity with two `accountable_to` rows is refused. | Test |
| FR-018-AC-4 | An entity without the row validates unchanged. | Test |

## Dependencies

- **Role definition**: [FR-020](ix://agent-ix/spec-artifacts-process/FR-020) declares the `RoleSpec` artifact type.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the `## Relationships` table.
