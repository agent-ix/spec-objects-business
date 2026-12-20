---
id: negative_026
title: "CustomerWithRelationshipList"
type: entity
object: entity
---
<!-- Refused: relationships are declared only as the Name | Verb | Target | Multiplicity table; a bullet list is refused. -->
# [negative_026] CustomerWithRelationshipList

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| customer_id | UUID | 1..1 | identity |

## Relationships

- lifecycle: owns state_machine_001
