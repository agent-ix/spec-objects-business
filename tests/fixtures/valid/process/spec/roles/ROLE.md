---
id: ROLE
role: synthetic role
version: 1
type: RoleSpec
---

# Synthetic role

## Purpose

Illustrative role definition for a typed cross-module reference.

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
| --- | --- | --- | --- | --- | --- | --- |
| ROLE-M01 | Example count | example:ledger | ledger.example_count | count | 1 | higher |

## Objectives

| ID | Objective | Metrics |
| --- | --- | --- |
| ROLE-O01 | Retain one synthetic check | ROLE-M01 |

## Rules

| ID | Rule | Objective | Class | Source |
| --- | --- | --- | --- | --- |
| ROLE-R01 | The role SHALL retain the example check. | ROLE-O01 | example | Synthetic example |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ROLE-R01-E1 | ROLE-R01 | example:ledger | ledger.example_trigger | deterministic | ledger.example_violations | evaluator | = | 0 | count | daily |
