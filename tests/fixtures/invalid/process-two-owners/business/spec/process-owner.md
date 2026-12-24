---
id: PROCESS-OWNER-SYN-001
title: Synthetic owned process
type: process
object: process
---

# Synthetic owned process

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

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| owner | accountable_to | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
| deputy | accountable_to | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
