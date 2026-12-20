---
id: PROCESS-TIMERS-SYN-001
title: "SyntheticTimedIntake"
type: process
object: process
---
# [PROCESS-TIMERS-SYN-001] SyntheticTimedIntake

A synthetic process with one BPMN timer of each definition kind.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| run_id | UUID | 1..1 | identity |

## Workflow

| Step | Kind | Consumes | Emits | Description |
|---|---|---|---|---|
| open_window | event | | | Open the synthetic intake window |
| await_reply | wait | | | Wait for the synthetic reply |
| sweep_queue | command | | | Sweep the synthetic queue |

## Timers

| Step | Kind | Value | Note |
|---|---|---|---|
| open_window | timeDate | 2026-01-05T09:00:00Z | extra |
| await_reply | timeDuration | PT48H | extra |
| sweep_queue | timeCycle | R/2026-01-05T00:00:00Z/P1D | extra |
