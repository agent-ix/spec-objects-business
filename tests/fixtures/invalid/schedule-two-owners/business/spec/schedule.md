---
id: schedule_001
title: "NightlyFulfilmentSweep"
type: schedule
object: schedule
---
<!-- schedule authoring template (spec-objects-business). Contract:
     - Frontmatter MUST carry id, title, type: schedule, object: schedule.
     - A schedule states timing intent for one process. Whether a run
       happened stays in the tool that ran it; record no run history here.
     - Each of these H2 sections holds exactly one inline-code value (the
       value between backticks, nothing else), read into the record key of
       the same name:
       "## Time Basis" (required): local-recurrence, elapsed-from-event or
         business-day-rule (hyphens, no spaces).
       "## RRule": an RFC 5545 RRULE, FREQ first. Required with
         local-recurrence.
       "## Time Zone": an IANA zone name. Required with local-recurrence.
       "## Elapsed": an ISO 8601 duration greater than zero. Required with
         elapsed-from-event.
       "## Expected Output" (required): what a run is expected to produce.
       "## On Delay" (required): what to do when a run is late.
     - "## Relationships" (H2): exactly one `schedules_process` row (a
       process), exactly one `owned_by_role` row (a RoleSpec of
       agent-ix/spec-artifacts-process), and at most one `anchored_on` row
       (an event). elapsed-from-event requires the `anchored_on` row.
     Schedule.json refuses a record that breaks any of these rules. -->
# [schedule_001] NightlyFulfilmentSweep

NightlyFulfilmentSweep is the timing intent for OrderFulfilment's nightly
sweep of runs that stalled during the day. It recurs at 02:00 local time.
One role is accountable for it. Whether a given night's sweep ran is
recorded by the scheduler that ran it, not here.

## Time Basis

`local-recurrence`

## RRule

`FREQ=DAILY;BYHOUR=2;BYMINUTE=0`

## Time Zone

`Europe/Paris`

## Expected Output

`A sweep summary listing every stalled run and the action taken`

## On Delay

`Run as soon as the window reopens and notify the owning role`

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| sweeps | schedules_process | process_001 | 1 |
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
| deputy | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
