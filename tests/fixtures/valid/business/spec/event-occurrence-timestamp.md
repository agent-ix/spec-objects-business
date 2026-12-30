---
id: invoice_recorded
title: InvoiceRecorded
type: event
object: event
---
# [invoice_recorded] InvoiceRecorded

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| invoice_id | UUID | 1..1 | |

## Source

`aggregate_root_001`

## Schema

```json
{
  "type": "object",
  "required": ["invoice_id"],
  "properties": {
    "occurred_at": { "type": "string", "format": "date-time" },
    "invoice_id": { "type": "string", "format": "uuid" }
  }
}
```
