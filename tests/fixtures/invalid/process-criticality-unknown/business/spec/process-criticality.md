---
id: PROCESS-CRITICALITY-SYN-001
title: Synthetic process of high criticality
type: process
object: process
criticality: urgent
---

# Synthetic process of high criticality

## Trigger

A synthetic request arrives.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Workflow

| Step | Kind | Consumes | Emits | Description |
|---|---|---|---|---|
| accept_request | command | | | Accept the synthetic request |

## Hand-off test

Someone new takes one synthetic request to its end using only this record.
