---
id: schedule_003
title: "WeeklyFulfilmentSweep"
type: schedule
object: schedule
---
# [schedule_003] WeeklyFulfilmentSweep

An RRULE with its `RRULE:` prefix and an end date, in a three-segment time zone.

NightlyFulfilmentSweep is the timing intent for OrderFulfilment's nightly
sweep of runs that stalled during the day. It recurs at 02:00 local time.
One role is accountable for it. Whether a given night's sweep ran is
recorded by the scheduler that ran it, not here.

## Time Basis

`local-recurrence`

## RRule

`RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR;UNTIL=20271231T000000Z`

## Time Zone

`America/Argentina/Buenos_Aires`

## Expected Output

`A sweep summary listing every stalled run and the action taken`

## On Delay

`Run as soon as the window reopens and notify the owning role`

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| sweeps | schedules_process | process_001 | 1 |
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
