---
id: FR-007
title: "Declare domain relationships as a Relationships table"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: "refines"
  - target: "ix://agent-ix/quoin/FR-104"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-076"
    type: "depends_on"
---
# FR-007: Declare domain relationships as a Relationships table

## Description

The manifest SHALL declare the quoin FR-104 `## Relationships` table on every
object type whose declaration record admits `relations` or a typed relation
key, and SHALL declare in
its `edge_types` every verb its `allowed_links` name, so that an artifact
states its domain relationships as rows Quire lowers to `relations`, and
Quire refuses every row whose verb, target, or multiplicity the module does
not admit.

## Inputs

- quoin FR-104: the `relationships` and `located-relationships` mapping tokens
  and the `Name | Verb | Target | Multiplicity | Source Multiplicity` table.
- quire-rs FR-076: the row checks, their
  refusal reasons, and the Quire CLI `validate --okf` and `extract --semantic`
  surfaces over a corpus of `--repo` members.
- The `edge_types` of `agent-ix/spec-artifacts-iso`
  (`spec_artifacts_iso/manifest.yaml`).
- The FR-004 record schemas: `Entity`, `AggregateRoot`, `Domain`, `Process` and `Schedule` admit `relations`; `Process` also admits `emits` and `Repository` admits `persists`. FR-014 governs which relationship rows a schedule requires.

## Outputs

- `relationships` and `located-relationships` in the manifest `semantic.mappings`.
- A `relationships` `table_row` locator on `domain`, `entity`, `aggregate_root`, `process`, `repository`, and `schedule`.
- One `edge_types` entry per verb any `allowed_links` names.
- A `## Relationships` table in the `domain`, `entity`, `aggregate_root`, `process`, `repository`, and `schedule` templates.
- Positive fixtures for a populated table, a header-only table, a prose-only
  section, and a target in another artifact. Negative cases cover the five
  row refusals, a list-form section, and a table on a type without `relations`.

## Behavior

- The manifest `semantic.mappings` SHALL include `relationships` and `located-relationships`. Domain, Entity, AggregateRoot, Process and Schedule `relations` and AggregateRoot `members` SHALL use the exact [semantic-core 0.5.0 RelationDecl schema](https://schemas.agent-ix.org/semantic-core/0.5.0/RelationDecl.json) for their items.
- The `domain`, `entity`, `aggregate_root`, `process`, `repository`, and `schedule` object types SHALL each declare the locator `relationships: { from: table_row, under_section: Relationships, required: false, assert: { columns: [Name, Verb, Target, Multiplicity, Source Multiplicity], optional_columns: [Source Multiplicity] } }`, with no `min_rows`. A header-only table extracts `available` with empty `relations` where the record schema admits that declaration. FR-014 specifies the required rows and cardinalities for Schedule.
- No other object type SHALL declare a `relationships` locator.
- Quire SHALL extract every accepted row into the typed `relations` stream with its name, target, both bounds and full span under Quoin FR-104.
- Quire SHALL project each `emits` row into `record.emits` for `aggregate_root` and `process`, and each `persists` row into `record.persists` for `repository`. The projected property holds the qualified target. Quire SHALL project the remaining rows under `record.relations` when the record schema declares it. A header-only table yields empty projected arrays for the applicable record keys.
- The `relationships` mapping token is module-wide, so on every one of the object types a `## Relationships` section is read as the FR-104 table: a list, fence, or diagram there is refused with `semantic.feature-not-extractable`, and a section holding only prose yields the warning `semantic.relationships-no-block` and extracts nothing.
- If an artifact whose object type declares no `relationships` locator or relation projection (`value_object`, `nested_entity`, `event`, `state_machine`, `enumeration`, `population`, `variant_set`, `graph`) authors a `## Relationships` table, then Quire SHALL refuse the record with `semantic.record-invalid` naming `relations` at the table header, with reason `unowned-relationships-table`. The rule applies to both populated and header-only tables.
- An `aggregate_root` SHALL author membership through composite rows in `## Relationships` (FR-010, Quoin FR-123). The event `source` continues to come from `## Source` (FR-010). The owner of a nested entity is a bundle fact.
- Both Order templates SHALL author the `lines` aggregate membership and the `placed` event declaration. The `placed` row supplies the exact `0..1` bound on OrderPlaced in the located relations stream, and supplies its target in `record.emits`. The event's Source and the OrderLifecycle `Draft` to `Placed` transition independently identify the publisher and the transition's emitted event. The event bound is a Business authoring fact.
- The manifest `edge_types` SHALL declare every verb an `allowed_links` entry names, each with the description, category, and inverse `agent-ix/spec-artifacts-iso` declares, so a registry that loads both modules merges identical entries.
- Each row's `Verb` SHALL be an `edge_types` verb the artifact's object type admits in `allowed_links`.
- Each row's `Target` SHALL be an artifact id whose object type satisfies that verb's `allowed_links` targets.
- Each row's `Multiplicity` SHALL give the target bound. A nonempty `Source Multiplicity` cell SHALL give the source bound. An omitted column or empty cell gives `0..*` under Quoin FR-104.
- `specializes` SHALL stay a frontmatter relationship only; a `specializes` row is refused (quire-rs FR-076 `generalization`).
- `entity.allowed_links.references` SHALL admit `value_object`, because `contains` asserts ownership and an entity can refer to a value object it does not own.
- `state_machine.allowed_links.references` SHALL admit `entity` and `aggregate_root`, naming the subject whose lifecycle it is.
- A `state_machine` declares no `relationships` locator, so it writes that edge in frontmatter `references` (the artifact-graph surface), never in a `## Relationships` table.
- The `## Relationships` table SHALL be the one authority for an artifact's domain relationships; frontmatter `relationships` is the artifact-graph surface, and no template declares a domain relationship there.
- Each template of a type with a `relationships` locator SHALL author a `## Relationships` table whose targets are template artifact ids. Both Customer forms SHALL include the `orders` reference to Order. The OrderRepository template SHALL include the `orders` persistence relationship to Order. The OrderFulfilment template SHALL show a header-only table, since its example workflow consumes OrderPlaced. A process-level `emits` relationship belongs in this table independently of the `Emits` cell on a workflow step.
- Corpus validation (`quire validate --okf` with `--repo` members) indexes every member, so it checks each row's target against the bundle and `allowed_links`; a target that is no artifact of the corpus or of an imported package is refused with `semantic.invalid-model-cell`. Single-document validation has no bundle index: a target in another artifact lowers with the advisory `semantic.unresolved-target` (`no-bundle-index`) and is not checked (amended 2026-12-20: was the Python `validate_document`). Checking such targets in `quoin validate` is `agent-ix/quoin#557`; `extract_semantic` with a bundle index checks them today.
- If a row names a verb outside `edge_types`, an inverse label, a target whose object type the verb does not admit, or a malformed endpoint bound, then Quire SHALL refuse it with `semantic.invalid-model-cell` at the row's line and the respective reason `unknown-verb`, `inverse-verb`, `target-not-allowed`, `multiplicity` (target) or `source-multiplicity` (source). Quire SHALL report `availability.relations` as `unavailable` with reason `entry-errors: lines <n>`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | `semantic.mappings` includes `relationships` and `located-relationships`. The Domain, Entity, AggregateRoot, Process and Schedule `relations` and AggregateRoot `members` items reference semantic-core 0.5.0 RelationDecl. Only `domain`, `entity`, `aggregate_root`, `process`, `repository`, and `schedule` declare the locator above, with no `min_rows`. The registry declares `specializes` and every `allowed_links` verb with its spec-artifacts-iso category and inverse. | Test |
| FR-007-AC-2 | Each published template with a `## Relationships` table validates in the module corpus and yields `availability.relations` `available`, with one typed declaration per row including `emits`. Every declaration carries the name, full span, verb, category, `composite`, qualified target and both bounds. Both aggregate forms retain the same composite rows. Both Customer forms retain the `orders` reference with identical relation values and their own authored span. OrderRepository retains the `orders` persistence row. A test using the Order relationships locator with an explicit source bound on its `lines` row retains source `1..1` and target `0..*` at the full authored row span. | Test |
| FR-007-AC-3 | The entity positive fixture validates and lowers one relation per row covering every non-`specializes` verb `entity` admits, with `composite` true exactly for `contains`. | Test |
| FR-007-AC-4 | The unknown-verb, inverse-verb, target-not-allowed, bad-target-multiplicity, and bad-source-multiplicity cases each fail strict corpus validation with `semantic.invalid-model-cell` at the row line, extract exactly one diagnostic with their reason, carry `availability.relations` `unavailable` with `entry-errors: lines <n>`, and lower no relation. The invalid source bound on the Order `lines` row reports reason `source-multiplicity` and the full authored row span. The inverse-verb message names the forward verb `aggregates` and the target `aggregate_root_001`. | Test |
| FR-007-AC-5 | The header-only entity fixture validates and extracts `availability.relations` `available` with empty `relations` and no Relationships diagnostic. | Test |
| FR-007-AC-6 | Only `Entity`, `AggregateRoot`, `Domain`, `Schedule` and `Process` declare the generic `relations` key. The `value_object` fixture fails strict corpus validation with `semantic.record-invalid` naming `relations` at the authored header for both populated and header-only tables, and extraction reports `unowned-relationships-table` there. Removing the table yields a valid record. | Test |
| FR-007-AC-7 | The list-form entity fixture fails with `semantic.feature-not-extractable` at the list line, and the prose-only entity fixture raises one `semantic.relationships-no-block` warning at the heading line, a finding under `--strict`. | Test |
| FR-007-AC-8 | In the corpus, the entity fixture whose row targets `aggregate_root_999`, which no corpus artifact declares, fails with `semantic.invalid-model-cell` at that row naming the target (amended 2026-12-20: was the single-document `semantic.unresolved-target` advisory through the Python `validate_document`). | Test |
| FR-007-AC-9 | A `process` artifact with the row `done emits event_001 0..1`, an `aggregate_root` artifact with the row `placed emits event_001 0..1`, and a `repository` artifact with the row `orders persists aggregate_root_001 0..*` each validate. The applicable `record.emits` or `record.persists` holds the qualified target, while the typed `relations` stream retains the complete declaration. A header-only OrderFulfilment table validates with `record.emits` and `relations` present and empty. Omitting the table yields `not_applicable` and omits both keys. A process `emits` row targeting an aggregate root and a repository `persists` row targeting an event each yield `semantic.invalid-model-cell` with reason `target-not-allowed` at the authored row. | Test |
| FR-007-AC-11 | `entity.allowed_links.references` admits `value_object`, so an entity can refer to a value object it does not own; `state_machine.allowed_links.references` admits `entity` and `aggregate_root`, so a lifecycle can name its subject. | Test |

## Dependencies

- Endpoint extraction, record projections and table ownership require [Quire #824](https://github.com/agent-ix/quire-rs/pull/824), [Quire #826](https://github.com/agent-ix/quire-rs/pull/826), and the semantic-core `RelationDecl` carrier.
- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-role-schemas.md); quoin FR-104; quire-rs FR-076 (`agent-ix/quire-rs#418`); `agent-ix/quire-rs#435` (derived `emits`), `agent-ix/quire-rs#440` (record-invalid line), `agent-ix/quire-rs#441` (column-assert error reported twice), `agent-ix/quoin#557` (bundle index in `quoin validate`)
- **Downstream**: [FR-005](./FR-005-executable-templates.md)
