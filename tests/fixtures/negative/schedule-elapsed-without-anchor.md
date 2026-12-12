---
id: negative_042
title: "FollowUpWithoutAnchor"
type: schedule
object: schedule
expect: semantic.record-invalid
because: "an elapsed-from-event schedule requires an anchored_on relation; this one has none"
---
# [negative_042] FollowUpWithoutAnchor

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
