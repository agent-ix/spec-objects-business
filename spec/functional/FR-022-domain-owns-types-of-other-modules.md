---
id: FR-022
title: "Let a domain own the records of a type that a module declares"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
---
# FR-022: Let a domain own the records of a type that a module declares

## Description

A domain owns the entities it contains. Some kinds of information need no
entity, because a module already declares their type: a customer account or an
invoice. The module SHALL let a `domain` own all records of such a type, without
an entity that repeats it and without a link to each record.

## Behavior

- The `contains` of a `domain` SHALL admit a `population`.
- A `population` lists types. Its `Type` cell SHALL admit the name of a type
  that a loaded module exports, as the type of a field does. A declaration of
  the bundle with the same name goes first.
- A domain that contains a population owns the records of each type listed.
- A type whose records a business keeps as data SHOULD carry the role
  `persistable` in the module that declares it. A decision, a finding or another
  statement about the business does not. No check reads the role yet: a population
  may list a type without it.
- The row carries the default multiplicity `0..*`.
- The manifest SHALL declare a `single_owner` check (quire-rs FR-111): a type
  listed by the populations of two domains is reported, once, with both domains.
  The check compares names, so two repositories that each declare a type of one
  name are reported too when they are loaded together. It is therefore advisory.
- The check compares populations only: an entity that one domain contains directly
  and another domain's population lists is not compared.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-022-CON-1 | A domain without a population and a population that no domain contains SHALL stay valid. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-022-AC-1 | A domain that contains a population of two types of another module validates with no entity for either, and extraction returns both types under the package of that module. | Test |
| FR-022-AC-2 | A population that lists a name which no declaration and no loaded module has is reported under strict validation. | Test |
| FR-022-AC-3 | A query from a population returns the domain that contains it and a system that is linked to it. | Test |
| FR-022-AC-4 | A type that the populations of two domains list is reported with both domains and both populations, whether the bundle or another module declares it; a type listed twice under one domain is not. | Test |

## Dependencies

- **Population**: [FR-006](./FR-006-model-table-locators.md) declares the `Members` table.
- **Relationships**: [FR-007](./FR-007-relationships-table.md) declares the `## Relationships` table.
- **Owner check**: an engine with `agent-ix/quire-rs` FR-111. An engine without it refuses the manifest.
