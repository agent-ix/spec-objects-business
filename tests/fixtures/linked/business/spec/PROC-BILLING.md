---
id: PROC-BILLING
title: "Bill a customer"
type: process
object: process
---
# Bill a customer

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Workflow

| Step | Kind | Consumes | Emits | Description |
|---|---|---|---|---|
| send_invoice | command | | | Send the invoice |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| runner | uses | ix://agent-ix/spec-objects-business/SYS-BILLING | 1 |
| books | uses | SYS-LEDGER | 1 |
| intake | uses | PIPE-INVOICES | 1 |
| ledger_access | uses | CON-LEDGER | 1 |
