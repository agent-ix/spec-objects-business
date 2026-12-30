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

| Step | Kind | Consumes | Emits | Description |
|---|---|---|---|---|
| hold_item | command | | | Hold the item |
| charge_account | command | | | Charge the account |
| free_item | compensation | | | Free the held item |
| cancel_all | compensation | | | Pay the charge back and free the item |

## Compensations

| Step | Undoes |
|---|---|
| free_item | Hold_Item |
| cancel_all | hold_item |
| cancel_everything | charge_account |
