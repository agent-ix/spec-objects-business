---
id: aggregate_root_001
title: "Order"
type: aggregate_root
object: aggregate_root
---
<!-- aggregate_root authoring skeleton, alternate Properties form: exactly the
     fields of aggregate_root.md as one ```sysml``` fence (FR-005-AC-2).
     - "## Relationships" (H2): author one row per domain relationship.
       Use `aggregates` or `contains` for each member of the consistency
       boundary. Name the target by artifact id and give its required
       Multiplicity. The optional trailing Source Multiplicity column
       defaults to `0..*` when absent or blank. Quire derives the record's
       `members` projection from composite rows. -->
# [aggregate_root_001] Order

## Properties

```sysml
attribute order_id : UUID[1..1] { identity }
attribute customer_id : UUID[1..1]
ref item status : OrderStatus[1..1]
ref item lines : OrderLine[0..*]
ref item subtotal : Money[1..1]
ref item shipping_fee : Money[1..1]
ref item grand_total : Money[1..1]
attribute placed_at : Timestamp[0..1]
```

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
(self.status = OrderManagement::OrderStatus::Placed or self.status = OrderManagement::OrderStatus::Paid or self.status = OrderManagement::OrderStatus::Shipped or self.status = OrderManagement::OrderStatus::Delivered) implies size(self.lines) >= 1
```

### DraftOrderHasNoPlacementTime

```filament
self.status = OrderManagement::OrderStatus::Draft implies not present(self.placed_at)
```

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| lines | aggregates | nested_entity_001 | 0..* |
| totals | contains | value_object_001 | 3..3 |
| status | references | enumeration_001 | 1..1 |
| placed | emits | event_001 | 0..1 |
