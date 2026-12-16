---
id: negative_040
title: "NightlySweepWithoutRRule"
type: schedule
object: schedule
expect: semantic.record-invalid
because: "a local-recurrence schedule requires rrule and time_zone; this one has no rrule"
---
# [negative_040] NightlySweepWithoutRRule

## Time Basis

`local-recurrence`

## Time Zone

`Europe/Paris`

## Expected Output

`A synthetic follow-up record for the placed order`

## On Delay

`Escalate to the owning role`

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| follows_up | schedules_process | process_001 | 1 |
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
