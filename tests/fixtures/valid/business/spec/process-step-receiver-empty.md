---
id: PROCESS-RECEIVER-SYN-002
title: Synthetic process without a receiver
type: process
object: process
---

# Synthetic process without a receiver

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| correlation_id | UUID | 1..1 | identity |

## Steps

| Step | Kind | Consumes | Emits | Receiver | Description |
|---|---|---|---|---|---|
| accept_request | command | | | | Receive the synthetic handoff |
