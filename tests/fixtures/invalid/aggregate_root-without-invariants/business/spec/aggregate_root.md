---
id: aggregate_root_001
title: "Order"
type: aggregate_root
object: aggregate_root
---
<!-- aggregate_root authoring skeleton (spec-objects-business). Contract:
     - Frontmatter MUST carry id, title, type: aggregate_root, object: aggregate_root.
     - "## Properties" (H2): the root's own typed fields, at least one
       carrying `identity`.
     - "## Invariants" (H2, required by AggregateRoot.json's `clauses`): the
       root exists to enforce invariants, so it declares at least one.
     - Each invariant owns one `filament` fence holding a Filament expression.
     - "## Relationships" (H2): author one row per domain relationship.
       Use `aggregates` or `contains` for each member of the consistency
       boundary. Name the target by artifact id and give its required
       Multiplicity. The optional trailing Source Multiplicity column
       defaults to `0..*` when absent or blank. Quire derives the record's
       `members` projection from composite rows. -->
# [aggregate_root_001] Order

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

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| lines | aggregates | nested_entity_001 | 0..* |
| placed | emits | event_001 | 0..1 |

All members share one transaction, so the aggregate is loaded and persisted
as a whole. Order is the only member addressable from outside the aggregate;
OrderLine instances are created, amended, and removed only through Order
operations, and the three Money values are recomputed whenever a line changes.
