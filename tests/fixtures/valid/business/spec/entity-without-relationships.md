---
id: entity_no_relationships
title: "Customer without relationships"
type: entity
object: entity
---
# [entity_no_relationships] Customer

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| customer_id | UUID | 1..1 | identity |
| email | String | 1..1 | minLength: 3, maxLength: 254 |
| email_verified | Boolean | 1..1 | |
| display_name | String | 1..1 | minLength: 1 |
| registered_at | Timestamp | 1..1 | |
| first_order_placed_at | Timestamp | 0..1 | |
| suspended | Boolean | 1..1 | |
| suspended_at | Timestamp | 0..1 | |
