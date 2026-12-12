---
id: negative_044
title: "TimedIntakeWithUnknownTimerKind"
type: process
object: process
expect: semantic.record-invalid
because: "a timer Kind is one of timeDate, timeDuration, timeCycle; timeSpan is none of them"
---
# [negative_044] TimedIntakeWithUnknownTimerKind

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
| open_window | timeDate | 2026-01-05T09:00:00Z |
| await_reply | timeSpan | PT48H |
| sweep_queue | timeCycle | R/2026-01-05T00:00:00Z/P1D |
