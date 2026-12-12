---
id: negative_014
title: "OrderWithObsoleteMembersTable"
type: aggregate_root
object: aggregate_root
expect: semantic.feature-not-extractable
because: "aggregate membership is authored in Relationships, so the obsolete Members table is refused at its header"
---
# [negative_014] OrderWithObsoleteMembersTable

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| order_id | UUID | 1..1 | identity |
| status | OrderStatus | 1..1 | |
| lines | OrderLine | 0..* | |

## Invariants

### PlacedPaidShippedOrDeliveredOrderCarriesAtLeastOneLine

```filament
(self.status = OrderManagement::OrderStatus::Placed or self.status = OrderManagement::OrderStatus::Paid or self.status = OrderManagement::OrderStatus::Shipped or self.status = OrderManagement::OrderStatus::Delivered) implies size(self.lines) >= 1
```

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| lines | aggregates | nested_entity_001 | 0..* |
| totals | contains | value_object_001 | 3..3 |

## Members

| Member | Multiplicity |
|---|---|
| OrderLine | 0..* |
| Money | 3..3 |
