---
id: shipment_event_envelope
title: ShipmentEventEnvelope
type: value_object
object: value_object
---
# [shipment_event_envelope] ShipmentEventEnvelope

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| producer | String | 1..1 | minLength: 1 |
| subject | String | 1..1 | minLength: 1 |
| occurred_at | Timestamp | 1..1 | |
| observed_at | Timestamp | 1..1 | |
