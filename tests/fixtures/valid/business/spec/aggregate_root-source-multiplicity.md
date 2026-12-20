---
id: aggregate_root_002
title: "BackOrder"
type: aggregate_root
object: aggregate_root
---
# [aggregate_root_002] BackOrder

An aggregate whose composite row states the multiplicity at its source end.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| order_id | UUID | 1..1 | identity |
| customer_id | UUID | 1..1 | |
| status | OrderStatus | 1..1 | |
| lines | OrderLine | 0..* | |
| subtotal | Money | 1..1 | |
| shipping_fee | Money | 1..1 | |
| grand_total | Money | 1..1 | |
| placed_at | Timestamp | 0..1 | |

## Invariants

The clauses the Order declaration enforces. Each clause owns one
`filament` fence under its own `### <clauseId>` heading.

### GrandTotalIsSubtotalPlusShippingFee

```filament
self.grand_total.amount_minor = self.subtotal.amount_minor + self.shipping_fee.amount_minor
```

### TotalsShareOneCurrency

```filament
self.subtotal.currency = self.grand_total.currency and self.shipping_fee.currency = self.grand_total.currency
```

### PlacedPaidShippedOrDeliveredOrderCarriesAtLeastOneLine

```filament
(self.status = domain_001::enumeration_001::Placed or self.status = domain_001::enumeration_001::Paid or self.status = domain_001::enumeration_001::Shipped or self.status = domain_001::enumeration_001::Delivered) implies (present(self.lines) and size(value(self.lines)) >= 1)
```

### DraftOrderHasNoPlacementTime

```filament
self.status = domain_001::enumeration_001::Draft implies not present(self.placed_at)
```

## Relationships

| Name | Verb | Target | Multiplicity | Source Multiplicity |
|---|---|---|---|---|
| lines | aggregates | nested_entity_001 | 0..* | 1..1 |
| placed | emits | event_001 | 0..1 | |

All members share one transaction, so the aggregate is loaded and persisted
as a whole. Order is the only member addressable from outside the aggregate;
OrderLine instances are created, amended, and removed only through Order
operations, and the three Money values are recomputed whenever a line changes.
