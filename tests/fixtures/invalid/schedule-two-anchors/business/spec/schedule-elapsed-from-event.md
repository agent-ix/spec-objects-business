---
id: SCHEDULE-ELAPSED-SYN-001
title: "OrderFollowUpSchedule"
type: schedule
object: schedule
---
# [SCHEDULE-ELAPSED-SYN-001] OrderFollowUpSchedule

A synthetic schedule that counts four hours from the anchoring event.

## Time Basis

`elapsed-from-event`

## Elapsed

`PT4H`

## Expected Output

`A synthetic follow-up record for the placed order`

## On Delay

`Escalate to the owning role`

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| follows_up | schedules_process | process_001 | 1 |
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
| anchor | anchored_on | event_001 | 1 |
| second_anchor | anchored_on | event_001 | 1 |
