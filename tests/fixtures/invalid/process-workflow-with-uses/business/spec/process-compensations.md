---
id: PROCESS-COMPENSATIONS-SYN-001
title: Synthetic process with ways back
type: process
object: process
---

# Synthetic process with ways back

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Workflow

| Step | Kind | Consumes | Emits | Uses | Description |
|---|---|---|---|---|---|
| hold_item | command | | | entity_001 | Hold the item |
| charge_account | command | | | | Charge the account |
| free_item | compensation | | | | Free the held item |
| cancel_all | compensation | | | | Pay the charge back and free the item |

## Compensations

| Step | Undoes |
|---|---|
| free_item | hold_item |
| cancel_all | hold_item |
| cancel_all | charge_account |
