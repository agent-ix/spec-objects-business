---
id: FR-010
title: "Give every record key one owner and one authored form"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: "refines"
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-123"
    type: "depends_on"
---
# FR-010: Give every record key one owner and one authored form

## Description

The module SHALL declare in each record schema only keys that quoin FR-123 (and
FR-071, FR-072, FR-104, FR-121, quire-rs FR-075 and FR-076) give exactly one
authored source, and SHALL name in its manifest and templates the sections that
fill them, so that no key is authored twice. A key that has no source (the unmapped keys
below) is stated as such and never filled by a second form.

## Inputs

- quoin FR-123, its "Downstream, `agent-ix/spec-objects-business`" list, and
  FR-121 for the `record-sections` token and the `## Source` inline-code id.
- The enumeration `## Values` table `Value | Description` that FR-006 already
  declares as the `values` locator with `min_rows: 1`. quoin FR-071 now
  publishes the same form, so the list form `- value — doc` stays refused
  (FR-006-AC-4) and no module change is needed for it.

## Outputs

- `Process.json` declaring `states`, `Domain.json` declaring `relations`, and
  `Domain.json` and `NestedEntity.json` declaring neither `members`,
  `ubiquitous_language` nor `owner`.
- `record-sections` in the manifest `semantic.mappings`, an event `source`
  locator, and a `## Source` section in the `event` template.
- An optional `stateField` key in `StateMachine.json`, authored through the
  `state_machine` template's documented `## State Field` section.
- A `relationships` locator and a `## Relationships` table on `domain`.
- Matching composite relationship rows in both `aggregate_root` templates.
- An optional read-only `members` projection in `AggregateRoot.json`.

## Behavior

The manifest SHALL pin `core_record` to `@agent-ix/quire-record` 1.0.0 and the
`enterprise` profile 2.0.0 owned by `agent-ix/spec-objects-enterprise` for all
thirteen types. Quire applies those frontmatter rules at each record root
before checking closure. Optional `classification` accepts `public`,
`internal`, `confidential` or `restricted`, `status` is a string and `updated` is a calendar date.
Quire SHALL diagnose `audience` with a rename to `classification`. The list below
governs payload keys. The module SHALL leave shared document fields out of
its payload models. The stricter standalone `ObjectFrontmatter` rules in FR-009 still
apply, including the required segmented id, title and type.

- Every top-level key of every record schema SHALL be, for its own object type, one of: `fields`, `clauses`, `operations`, `operationExpressions` (FR-071, FR-072), `relations` (FR-104), `emits`, `persists` (FR-076, from `## Relationships` rows), `source` (FR-121), `stateField` of `state_machine` (FR-081), `variants` of `variant_set` (FR-011, read from its `## Variants` table by FR-081), `values`, `states`, `transitions`, `steps`, `vocabulary` (FR-123), `members` of `aggregate_root` (FR-123), `timers` of `process` and `time_basis`, `rrule`, `time_zone`, `elapsed`, `expected_output` and `on_delay` of `schedule` (FR-014, read by FR-121 record-sections), or one of the unmapped keys `members` and `extent` of `population` (FR-123-AC-8 lists population `members` as unmapped; `extent` is in no owned list). A key outside that list for its object type fails FR-010-AC-1.
- `population` `members` and `extent` SHALL be unmapped: no extractor copies them into the record, so they are declared for hand-built records only. The `population` frontmatter `extent` is the only authored form of `extent`, and no template SHALL author an `## Extent` section, which the module-wide `record-sections` token would otherwise read as a second authored form. Its `## Members` table stays a model table (FR-006).
- No record schema SHALL declare `owner` or `ubiquitous_language`. The owner of a nested entity is the single inbound `aggregates` or `contains` edge the bundle declares for it, a bundle rule (`single_owner` in its construct, FR-008) that no per-artifact extraction carries; its `## Parent` section stays human-facing prose. The `ubiquitous_language` section prose stays a body-extraction string, not a record key; the structured key is `vocabulary`.
- `Domain.json` SHALL declare `relations` and no `members`, and the `domain` object type SHALL declare the FR-007 `relationships` locator, because a domain has no member table and its `contains` edges are domain relationships.
- `Process.json` SHALL declare `states` as `EnumValue[]`, matching the `process` `States` locator FR-006 declares, so a process with a `## States` table yields a record its schema accepts.
- The manifest `semantic.mappings` SHALL name `record-sections`, and the `event` object type SHALL declare an optional `source` locator (`section_body` after `Source`), whose section holds exactly one inline-code artifact id (`` `aggregate_root_001` ``, backticks and nothing else, the form FR-121 reads a scalar key from), the aggregate root that publishes the event.
- The `state_machine` record schema SHALL declare `stateField` as an optional semantic-core `Identifier`. Its sole authored source is a `## State Field` section containing one inline-code property name. The name can refer to a field the machine declares in `## Properties` or to an effective inherited field. Quire's `record-sections` mapping projects the name as `record.stateField` and supplies a matching `recordSources` entry. An absent section leaves the key absent. Field resolution and machine admission follow [Filament Core Data FR-143](https://github.com/agent-ix/filament-core-data/blob/main/spec/functional/FR-143-lift-object-type-artifacts-to-their-constructs.md).
- No template SHALL author an `## Owner`, `## Extent`, `## Emits` or `## Persists` section; `emits` and `persists` are `## Relationships` rows.
- Both `aggregate_root` templates SHALL author OrderLine membership in `## Relationships` with the composite `lines` row. Quire SHALL derive the optional read-only record `members` from composite rows under Quoin FR-123. The module SHALL declare no aggregate `members` locator. The required singleton OrderStatus field and the required singleton Money fields `subtotal`, `shipping_fee`, and `grand_total` own the status and totals facts.
- If an aggregate artifact has a table under `## Members`, then Quire SHALL emit `semantic.feature-not-extractable` at the header with reason `aggregate-members-table` and direct the author to `## Relationships`. The independent population `## Members` table follows FR-006.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-010-CON-1 | The module SHALL NOT copy a quire-rs or quoin fixture; the extraction of `values`, `states`, `transitions`, `steps`, `members`, `vocabulary` and `source` into the record is those repositories' to prove. | Boundary | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | Every top-level key of every shipped record schema is in the owner list above, none declares `owner` or `ubiquitous_language`, `Domain.json` declares `relations` and no `members`, and `Process.json` declares `states`. | Test |
| FR-010-AC-2 | A `Process` record with `states` entries validates and one whose entry lacks `value` fails; a `Domain` record with `relations` validates while one with `members` or `ubiquitous_language` fails. | Test |
| FR-010-AC-3 | The manifest `semantic.mappings` names `record-sections`; `event` declares the optional `source` locator; the `event` template's `## Source` holds exactly one inline-code id, in backticks, naming an `aggregate_root` template. The extracted `record.source` holds that aggregate's qualified artifact ID. | Test |
| FR-010-AC-4 | `nested_entity` keeps `## Parent` as a required prose locator, and no template authors an `## Owner`, `## Extent`, `## Emits` or `## Persists` section. | Test |
| FR-010-AC-5 | Each `aggregate_root` template authors the same composite `lines` row and extracts it as the sole aggregate `members` entry. Both preserve the same required singleton OrderStatus and three named Money fields. The aggregate manifest has no `members` locator and `AggregateRoot.json` declares `members` optional and read-only. An obsolete aggregate `## Members` table emits `semantic.feature-not-extractable` with reason `aggregate-members-table` at its table header. | Test |
| FR-010-AC-6 | The `domain` template validates under the module's bundle package and authors three `contains` rows for Order, Customer, and OrderLifecycle with default bounds on both ends. | Test |
| FR-010-AC-7 | All thirteen closed declaration schemas use the exact module-wide CoreRecord and profile pins without copying metadata into payloads. Quire accepts valid or absent metadata, rejects malformed metadata and preserves the FR-009 document rules. | Test |
| FR-010-AC-8 | The sealed state machine record validates with an identifier-valued `stateField` or with the key absent and rejects non-identifiers. The state machine template documents `## State Field`. Adding the section with one inline-code property name yields `record.stateField` and its located `recordSources` entry. Removing the section omits both. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-role-schemas.md), [FR-006](./FR-006-model-table-locators.md), [FR-007](./FR-007-relationships-table.md); quoin FR-123 and FR-121; quire-rs FR-075 and FR-076
- Aggregate projection and obsolete-table refusal use [quire-rs #823](https://github.com/agent-ix/quire-rs/issues/823) and the coordinated semantic-core carrier. Quire FR-081 owns record-section extraction.
