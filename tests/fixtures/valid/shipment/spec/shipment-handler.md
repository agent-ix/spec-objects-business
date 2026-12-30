---
id: SHIP
role: Shipment handler
version: 1
type: RoleSpec
---

# Shipment handler

## Purpose

Handle shipment requests and retain evidence of the recorded release outcome.

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
| --- | --- | --- | --- | --- | --- | --- |
| SHIP-M01 | Evidence count | example:shipment-ledger | shipment.release_evidence_count | count | 1 | higher |

## Objectives

| ID | Objective | Metrics |
| --- | --- | --- |
| SHIP-O01 | Retain one evidence record per release | SHIP-M01 |

## Rules

| ID | Rule | Objective | Class | Source |
| --- | --- | --- | --- | --- |
| SHIP-R01 | The handler SHALL retain the release evidence. | SHIP-O01 | example | Shipment request specification |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SHIP-R01-E1 | SHIP-R01 | example:shipment-ledger | shipment.release_recorded | deterministic | shipment.release_evidence_missing | evaluator | = | 0 | count | daily |
