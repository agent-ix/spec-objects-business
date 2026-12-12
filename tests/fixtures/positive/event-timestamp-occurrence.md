---
id: EVENT-OCCURRENCE-SYN-001
title: "SyntheticReadingRecorded"
type: event
object: event
---
# [EVENT-OCCURRENCE-SYN-001] SyntheticReadingRecorded

A synthetic event whose payload names only kernel scalars. Its
`occurred_at` row is the occurrence field `Event.json` requires: the engine
extracts the `Timestamp` cell as the tagged target
`{ "kind": "KernelScalar", "value": "Timestamp" }` (PLAT-2214).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| reading_id | UUID | 1..1 | |
| reading_value | Integer | 1..1 | min: 0 |

## Schema

```json
{
  "type": "object",
  "required": ["occurred_at", "reading_id", "reading_value"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "reading_id": { "type": "string", "format": "uuid" },
    "reading_value": { "type": "integer", "minimum": 0 }
  }
}
```
