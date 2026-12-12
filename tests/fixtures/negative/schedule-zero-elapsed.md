---
id: negative_043
title: "FollowUpAfterNoTime"
type: schedule
object: schedule
expect: semantic.record-invalid
because: "an elapsed-from-event schedule requires an elapsed duration greater than zero; PT0S is zero"
---
# [negative_043] FollowUpAfterNoTime

## Time Basis

`elapsed-from-event`

## Elapsed

`PT0S`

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
