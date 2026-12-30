---
id: PROCESS-COMPENSATIONS-SYN-002
title: Synthetic handoff with a way back
type: process
object: process
---

# Synthetic handoff with a way back

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Steps

| Step | Kind | Receiver | Description |
|---|---|---|---|
| hold_item | command | ix://agent-ix/spec-artifacts-process/ROLE | Hold the item |
| free_item | compensation | | Free the held item |

## Compensations

| Step | Undoes |
|---|---|
| free_item | hold_item |
