---
id: DOM-BILLING
title: "Billing"
type: domain
object: domain
---
# Billing

## Bounded Context

Billing owns the accounts of customers and the invoices they receive.

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| records | contains | POP-BILLING | 0..* |
