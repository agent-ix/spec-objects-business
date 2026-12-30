---
id: domain_001
title: "OrderManagement"
type: domain
object: domain
---
<!-- domain authoring template (spec-objects-business). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: domain, object: domain.
     - "## Bounded Context" (H2, required): the context boundary and what it
       owns vs. what it delegates to neighbouring contexts. This is the
       domain object's kernel — the one thing only the domain FR can say.
     - "## Entities" (H2, OPTIONAL): a summary list only. Entities are
       first-class `entity` FRs linked from this domain via `contains`
       relationship edges; do not duplicate their definitions here.
     - "## Entity Relationship Diagram" (H2, OPTIONAL): a mermaid diagram of
       the whole domain, extracted as `erd`.
     - "## Ubiquitous Language" (H2, optional): shared vocabulary prose is
       preserved by body extraction as `ubiquitous_language` (display only,
       no record key); a `| Term | Description |` table is extracted as
       structured `vocabulary` entries.
     - "## Relationships" (H2, optional): a `| Name | Verb | Target | Multiplicity |`
       table of `contains` rows naming the declarations the domain owns. To
       own all records of a type that another module declares, contain a
       population that lists the type.
     A domain declares a boundary, not data: it carries no "## Properties"
     and no "## Invariants" (Domain.json forbids `fields` and `operations`). -->
# [domain_001] OrderManagement

## Bounded Context

The OrderManagement context owns the lifecycle of a customer order from the
moment a cart is converted into an order until the order is shipped or
cancelled. It is the system of record for order state, order lines, and
captured totals. Pricing and tax computation belong to the Pricing context;
stock levels belong to the Inventory context; card authorisation belongs to
the Payments context. OrderManagement consumes those contexts through
published events and anti-corruption adapters and never reaches into their
data stores directly.

## Entities

- **Order** — aggregate root for a single customer purchase, identified by
  `order_id`; owns its order lines and enforces all order invariants.
- **OrderLine** — nested entity local to an Order, identified by
  `line_number` within its parent; never referenced from outside the
  aggregate.
- **Customer** — standalone entity identified by `customer_id`; referenced
  from Order by identity only.

## Entity Relationship Diagram

```mermaid
erDiagram
    ORDER ||--|{ ORDER_LINE : contains
    CUSTOMER ||--o{ ORDER : places
    ORDER {
        uuid order_id PK
        string state
        money captured_total
    }
    ORDER_LINE {
        int line_number PK
        uuid sku
        int quantity
    }
```

## Ubiquitous Language

| Term | Description |
|---|---|
| Place | Convert a draft order into a binding purchase request |
| Capture | Confirm payment for a placed order at the authorised amount |
| Fulfilment | The pick, pack, and ship work that completes a paid order |
| Cancellation window | The period during which a placed order may still be cancelled without compensation steps |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| orders | contains | aggregate_root_001 | 0..* |
| customers | contains | entity_001 | 0..* |
| order_lifecycle | contains | state_machine_001 | 0..* |
