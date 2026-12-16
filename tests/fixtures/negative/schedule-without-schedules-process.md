---
id: negative_041
title: "FollowUpWithoutProcess"
type: schedule
object: schedule
expect: semantic.record-invalid
because: "a schedule carries exactly one schedules_process relation; this one has none"
---
# [negative_041] FollowUpWithoutProcess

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
| owner | owned_by_role | ix://agent-ix/spec-artifacts-process/ROLE | 1 |
| anchor | anchored_on | event_001 | 1 |
