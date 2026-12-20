---
id: state_machine_002
title: "OrderLifecycleBound"
type: state_machine
object: state_machine
---
# [state_machine_002] OrderLifecycleBound

The OrderLifecycle declarations with an authored state binding and an Operations section that holds only its subsections.

The Order aggregate moves through these states. Transitions are commands on
the aggregate root. Placing an order publishes OrderPlaced. Cancellation is
allowed only from Draft and Placed: the Transitions table declares no
`cancel` or `discard` row from any later state.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| order_id | UUID | 1..1 | |
| current_state | OrderStatus | 1..1 | |
| entered_state_at | Timestamp | 1..1 | |
| placed_at | Timestamp | 0..1 | |

## State Field

`current_state`

## Invariants

The clauses the OrderLifecycle declaration enforces. Each clause owns one
`filament` fence under its own `### <clauseId>` heading.

### DraftOrderHasNoPlacementTime

```filament
self.current_state = domain_001::enumeration_001::Draft implies not present(self.placed_at)
```

### OrderPastPlacementRecordsItsPlacementTime

```filament
(self.current_state = domain_001::enumeration_001::Placed or self.current_state = domain_001::enumeration_001::Paid or self.current_state = domain_001::enumeration_001::Shipped or self.current_state = domain_001::enumeration_001::Delivered) implies present(self.placed_at)
```

## Operations

### place

Convert a draft order into a binding purchase request.

Post: OrderPastPlacementRecordsItsPlacementTime

### discard

Abandon a draft order before it is placed.

### capture_payment

Confirm payment for a placed order at the authorised amount.

### cancel

Cancel a placed order before payment capture succeeds.

### ship

Hand the paid order to the carrier.

### confirm_delivery

Record the carrier's delivery confirmation.

## States

| State | Description |
|---|---|
| Draft | The order is being assembled and binds nobody |
| Placed | The customer committed to the order |
| Paid | Payment was captured at the authorised amount |
| Shipped | The carrier holds the order |
| Delivered | The carrier confirmed delivery |
| Cancelled | The order ended before payment capture |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Draft | Placed | place | | OrderPlaced |
| Draft | Cancelled | discard | | |
| Placed | Paid | capture_payment | | |
| Placed | Cancelled | cancel | | |
| Paid | Shipped | ship | | |
| Shipped | Delivered | confirm_delivery | | |
