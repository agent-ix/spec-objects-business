---
id: shipment_release_approved
title: ShipmentReleaseApproved
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://example-org/shipment/shipment_event_envelope
---
# [shipment_release_approved] ShipmentReleaseApproved

## Properties

The occurrence field projects the value of the shared envelope's `occurred_at` field.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 1..1 | |
| request_id | UUID | 1..1 | |

## Schema

```json
{
  "type": "object",
  "required": ["occurred_at", "request_id"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "request_id": { "type": "string", "format": "uuid" }
  }
}
```
