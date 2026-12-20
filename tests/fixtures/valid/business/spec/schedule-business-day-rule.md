---
id: schedule_002
title: "BusinessDaySweep"
type: schedule
object: schedule
---
# [schedule_002] BusinessDaySweep

A business-day rule needs neither an RRULE nor a time zone.

NightlyFulfilmentSweep is the timing intent for OrderFulfilment's nightly
sweep of runs that stalled during the day. It recurs at 02:00 local time.
One role is accountable for it. Whether a given night's sweep ran is
recorded by the scheduler that ran it, not here.

## Time Basis

`business-day-rule`

## Expected Output

`A sweep summary listing every stalled run and the action taken`

## On Delay

`Run as soon as the window reopens and notify the owning role`

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| sweeps | schedules_process | process_001 | 1 |
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
