---
id: PROC-CREDIT
title: "Credit a customer"
type: process
object: process
---
# Credit a customer

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Steps

| Step | Kind | Consumes | Emits | Receiver | Uses | Description |
|---|---|---|---|---|---|---|
| raise_credit | command | | | ix://agent-ix/spec-artifacts-process/ROLE | SYS-BILLING | Raise the credit note |
| load_credit | command | | | | PIPE-INVOICES | Pass the credit note on |
| book_credit | command | | | | CON-LEDGER | Book the credit note |
| tell_customer | command | | | | | Tell the customer |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| runner | uses | SYS-BILLING | 1 |
