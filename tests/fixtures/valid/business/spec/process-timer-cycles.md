---
id: PROCESS-TIMERS-SYN-002
title: "SyntheticCycledIntake"
type: process
object: process
---
# [PROCESS-TIMERS-SYN-002] SyntheticCycledIntake

A synthetic process with one timeCycle timer in each ISO 8601 repeating-interval form.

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

| Step | Kind | Value |
|---|---|---|
| open_window | timeCycle | R/P1D/2026-01-05T00:00:00Z |
| await_reply | timeCycle | R/P1W |
| sweep_queue | timeCycle | R5/2026-01-05T00:00:00Z/2026-02-05T00:00:00Z |
