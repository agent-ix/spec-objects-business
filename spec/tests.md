---
id: TM-001
title: "spec-objects-business Test Matrix"
type: TestMatrix
relationships:
  - target: "ix://agent-ix/spec-objects-business/FR-001"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-002"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-003"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-005"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-006"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-007"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-008"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-009"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-010"
    type: covers
  - target: "ix://agent-ix/spec-objects-business/FR-011"
    type: covers
---
# Test Matrix

## Overview

This matrix is the verification contract for the module: the manifest
activation requirement (FR-001, issue #1 era) and the issue #4 semantic data
schemas, model tables, relationships, construct declarations and object ids (US-001, the functional requirements, IT-002). Coverage is complete when
every acceptance criterion and named constraint maps to at least
one test case. Rows are `🚧` until a tagged test asserts them; `quoin validate --strict` reports no findings on this branch, and the rows still `🚧` are the ones whose evidence needs an environment this repository cannot provision (a running `filament-core-service`, a Quoin with the semantic installer).

## Test Matrix Rules

1. Every acceptance criterion and named constraint has at least one test case.
2. Both Properties forms (typed table, `sysml` fence) and every object type are tested.
3. Item-rule boundaries are tested at their allowed and refused edges (zero versus one identity field, empty versus one-item arrays).
4. Every named refusal (unknown key, both forms, dangling clause, non-Identifier token, undeclared model form, unknown state, trigger, or step kind, unknown or inverse relationship verb, disallowed relationship target, malformed relationship multiplicity, list-form Relationships section, Relationships table on a type without `relations`) has a failing fixture.
5. Availability states (`available`, `not_applicable`, `missing`) are tested per declaration kind.
6. Legacy artifacts, the empty record, and unresolved tokens are covered as edge cases.

## Requirements Traceability

### Stakeholder Requirement Coverage

| Stakeholder Req | Trace to US/FR | Test/Validation | Status |
|---|---|---|---|
| StR-001 | US-001, FR-001..FR-005 | TC-005, TC-006, TC-075 | 🚧 VC-1/VC-2 need a running filament-core |

### User Story Coverage

| User Story | Acceptance Criteria | Test Cases | Status |
|---|---|---|---|
| US-001 | US-001-EX-1..3 (illustrative) implemented by FR-002..FR-005 | TC-050, TC-053, TC-070 | 🚧 TC-070 needs a Quoin with the semantic installer |

### Functional Requirement Coverage

| Functional Req | Acceptance Criteria | Test Cases | Status |
|---|---|---|---|
| FR-001 | FR-001-AC-2..4 | TC-002..TC-004 | 🚧 AC-2..AC-4 need a running filament-core |
| FR-002 | FR-002-AC-2..4, FR-002-AC-6, FR-002-AC-7, FR-002-AC-9, FR-002-CON-1..4 | TC-011..TC-013, TC-015..TC-019, TC-071, TC-073 | ✅ |
| FR-003 | FR-003-AC-1..2, FR-003-AC-4..7, FR-003-CON-1 | TC-020, TC-021, TC-024..TC-027, TC-131 | ✅ AC-5 is a Demonstration; AC-6's naming half is an expected failure |
| FR-004 | FR-004-AC-1..12, FR-004-CON-1..2 | TC-030..TC-041, TC-042 | ✅ |
| FR-005 | FR-005-AC-1..8, FR-005-CON-1..2 | TC-050..TC-059 | ✅ |
| FR-006 | FR-006-AC-1..8, FR-006-CON-1 | TC-080..TC-088 | 🚧 CON-1 (TC-088) is an expected failure blocked on filament-core-service#31; AC-8 is an Inspection |
| FR-007 | FR-007-AC-1..9, AC-11 | TC-089..TC-097, TC-110 | ✅ AC-6 asserts that a line is reported; the table line is `agent-ix/quire-rs#440` |
| FR-008 | FR-008-AC-1, AC-3, AC-5..7 | TC-099, TC-101, TC-106, TC-108, TC-109 | ✅ AC-1 holds `population` without a construct while filament-core-data#174 is open |
| FR-009 | FR-009-AC-1..3 | TC-103..TC-105 | ✅ |
| FR-010 | FR-010-AC-8 | TC-125 | ✅ |
| FR-011 | FR-011-AC-1, FR-011-AC-2, FR-011-AC-3, FR-011-AC-4 | TC-118, TC-119, TC-120, TC-121 | ✅ |
| FR-012 | FR-012-AC-1..3, FR-012-CON-1 | TC-122, TC-123 | ✅ |
| FR-013 | FR-013-AC-1..6, FR-013-CON-1..3 | TC-080, TC-124 | ✅ TC-124 passes on released Quire 0.67.1; AC-6 is covered by the authoring note |
| FR-014 | FR-014-AC-1..6, FR-014-CON-1..3 | TC-127, TC-128, TC-129, TC-130, TC-054 | 🚧 TC-127..TC-129 pass on schema evidence; TC-130 and the TC-054 negatives await a run with the quire wheel, and pass `quire validate --okf --strict` (quire 0.53.4, engine 0.63.5) |
| FR-015 | FR-015-AC-1..4, FR-015-CON-1..2 | TC-132, TC-133, TC-134 | ✅ TC-134 checks the declared-dependency load |
| FR-016 | FR-016-AC-1..4, FR-016-CON-1 | TC-135, TC-136, TC-137, TC-138, TC-139 | ✅ TC-136 and TC-137 are ignored by `cargo test` and run on request |
| FR-017 | FR-017-AC-1..3 | TC-134, TC-146, TC-147 | ✅ |
| FR-018 | FR-018-AC-1..4, FR-018-CON-1 | TC-141, TC-142 | ✅ |
| FR-019 | FR-019-AC-1..4, FR-019-CON-1..2 | TC-143, TC-144, TC-145, TC-154 | ✅ |
| FR-020 | FR-020-AC-1..5, FR-020-CON-1..2 | TC-134, TC-147, TC-148, TC-149, TC-150 | ✅ TC-134 checks the declared-dependency load |
| FR-021 | FR-021-AC-1..3, FR-021-CON-1 | TC-151, TC-152 | ✅ |
| FR-022 | FR-022-AC-1..3, FR-022-CON-1 | TC-147, TC-150, TC-153 | ✅ CON-1: the valid corpus holds a domain without a population and populations outside a domain |
| FR-024 | FR-024-AC-1..3, FR-024-CON-1 | TC-155, TC-156, TC-157 | ✅ |

### Integration Test Coverage

| Integration Test | Success Criteria | Test Cases | Coverage Status |
|---|---|---|---|
| IT-001 | IT-001-SC-01..04 | TC-002..TC-004 | 🚧 needs a running filament-core |
| IT-002 | IT-002-SC-01..06 | TC-070 | 🚧 needs a Quoin with the semantic installer |

## Test Case Summary

| Test ID | Title | Type | Priority | Traces To | Status |
|---|---|---|---|---|---|
| TC-002 | Activation against a clean filament-core returns 200 | Integration | P1 | FR-001-AC-2 | 🚧 needs a running filament-core |
| TC-003 | Re-activation is a content-hash no-op | Integration | P1 | FR-001-AC-3 | 🚧 needs a running filament-core |
| TC-004 | Every declared contribution appears in the registry tables | Integration | P1 | FR-001-AC-4 | 🚧 needs a running filament-core |
| TC-005 | Module activation registers the declared contents | Demonstration | P2 | StR-001-VC-1 | 🚧 needs a running filament-core |
| TC-006 | Generators produce valid artifacts from the shipped templates and schemas | Manual | P2 | StR-001-VC-2 | 🚧 |
| TC-011 | Every shipped schema declares the 2020-12 `$schema` and the `$id` matching its file name | Unit | P0 | FR-002-AC-2 | ✅ |
| TC-012 | Shipped siblings, the npm-pinned grammar, and the four exact located-carrier references resolve offline, including the carrier's shared grammar references | Unit | P0 | FR-002-AC-3 | ✅ |
| TC-013 | `make schemas-check` exits zero on the committed tree and non-zero naming a mutated schema | Integration | P1 | FR-002-AC-4 | ✅ |
| TC-015 | The built wheel contains every exported schema file | Integration | P1 | FR-002-AC-6 | ✅ |
| TC-016 | Two generator runs over one source are byte-identical | Integration | P1 | FR-002-CON-3 | ✅ |
| TC-017 | The build uses the official `@typespec/json-schema` emitter only and no emitted file is hand-edited | Inspection | P2 | FR-002-CON-1 | ✅ |
| TC-018 | No `.npmrc`, no `file:`/`link:` dependency | Inspection | P2 | FR-002-CON-2 | ✅ |
| TC-019 | `package-lock.json` resolves every package from public npm and records the exact semantic-core version and SHA-512 integrity | Unit | P2 | FR-002-CON-4 | ✅ |
| TC-020 | The `semantic` block equals the nine admitted keys and `exports` equals every object type | Unit | P0 | FR-003-AC-1, FR-003-CON-1 | ✅ |
| TC-021 | Every exported type's `data_schema` is the reference form | Unit | P0 | FR-003-AC-2 | ✅ |
| TC-024 | `quire.Registry.load_from` lists every archetype | Integration | P0 | FR-003-AC-4 | ✅ |
| TC-025 | `validate_document` on every template reports no `semantic.*` load failure | Integration | P0 | FR-003-AC-4 | ✅ |
| TC-026 | An unknown `semantic` key is refused by the loader; the refusal names the key or path | Integration | P1 | FR-003-AC-6 | ✅ refusal verified; the naming half is an expected failure blocked on quire-rs#221 |
| TC-027 | `quoin module install path:` succeeds, lists the module, and the prior entry is restored | Manual | P1 | FR-003-AC-5 | 🚧 |
| TC-030 | Each schema differs from every other in a required, forbidden, or item rule; none is `type: object` only | Unit | P0 | FR-004-AC-1 | ✅ |
| TC-031 | Entity: identity record validates; identity flag removed fails; no `fields` fails | Integration | P0 | FR-004-AC-2 | ✅ |
| TC-032 | Value object: no-identity record validates; one identity fails; `relations` fails | Integration | P0 | FR-004-AC-3 | ✅ |
| TC-033 | Aggregate root: identity plus one clause validates; no `clauses` fails | Integration | P0 | FR-004-AC-4 | ✅ |
| TC-034 | The authored Event validates. The schema requires the tagged `Timestamp` kernel scalar and refuses a named type in its place, an identity field, or `operations` | Integration | P0 | FR-004-AC-5 | ✅ |
| TC-035 | Repository: one operation validates; `fields` fails; empty `operations` fails | Integration | P0 | FR-004-AC-6 | ✅ |
| TC-036 | State machine: one operation validates with `states` and `transitions`; a transition without `trigger` fails; a transition `guardExpression` validates, a malformed one fails, and `guard` with `guardExpression` fails | Integration | P1 | FR-004-AC-7 | ✅ |
| TC-037 | Process: identity record validates with `steps` and `emits`; a step outside `StepKind` fails | Integration | P1 | FR-004-AC-8 | ✅ |
| TC-038 | Empty record validates for Domain, Enumeration, Population, VariantSet, and Graph only; `fields` on any of them fails; a population `extent` outside `closed`/`open` fails; population `members` (type only) validate only against Population | Integration | P0 | FR-004-AC-9, FR-004-CON-2 | ✅ |
| TC-039 | Placeholder `unresolved` target is accepted by the schema and reported by the extractor; a bare token is refused | Integration | P1 | FR-004-AC-10 | ✅ |
| TC-040 | No module schema redeclares a semantic-core model; every grammar item is a `$ref` to semantic-core | Unit | P1 | FR-004-CON-1 | ✅ |
| TC-041 | Nested entity: local identity validates; `relations` and `owner` fail | Integration | P1 | FR-004-AC-11 | ✅ |
| TC-042 | Each of the five operation-bearing role schemas validates `operationExpressions` entries; a bad `slot` or a missing `expression` fails; `Repository` refuses the key | Integration | P1 | FR-004-AC-12 | ✅ |
| TC-050 | Every template (every type plus three alternates) validates with no error | Integration | P0 | FR-005-AC-1 | ✅ |
| TC-051 | Table and `sysml` templates extract to identical normalized fields. Both Order forms carry optional `lines` with multiplicity `0..*`. | Integration | P0 | FR-005-AC-2, FR-005-CON-2 | ✅ |
| TC-052 | Under the template bundle index every template extracts with zero errors and zero unresolved tokens | Integration | P0 | FR-005-AC-3 | ✅ |
| TC-053 | Availability states per template (fields, clauses, operations) match the type's declared set | Integration | P1 | FR-005-AC-4 | ✅ |
| TC-054 | Every negative fixture fails with its `expect:` code under the module's bundle package and the twenty-six named cases, including the six FR-007 relationship negatives by name, exist | Integration | P0 | FR-005-AC-5 | ✅ |
| TC-055 | Every template's H2 set is asserted by the manifest and includes every required heading | Unit | P1 | FR-005-AC-6 | ✅ |
| TC-056 | Every template is placeholder-free with non-empty asserted sections | Unit | P2 | FR-005-AC-7 | ✅ |
| TC-057 | A Properties section holding both a table and a fence is refused at the second form | Integration | P1 | FR-005-CON-2 | ✅ |
| TC-058 | No corpus repository or vendored fixture is edited by the change (diff over the branch) | Inspection | P2 | FR-005-CON-1 | ✅ |
| TC-059 | Template titles are distinct `Identifier`s outside `KernelScalar`, and `object` equals `type` in every template frontmatter | Unit | P1 | FR-005-AC-8 | ✅ |
| TC-070 | Quoin install roundtrip with state restore | Manual | P1 | IT-002-SC-01..IT-002-SC-06, FR-003-AC-5 | 🚧 needs a Quoin with the semantic installer |
| TC-071 | The packed npm tarball contains `manifest.yaml` and a sibling `schemas/<Model>.json` per export | Integration | P1 | FR-002-AC-7 | ✅ |
| TC-073 | `make schemas-check` names a stale committed schema with no emitted counterpart and writes nothing | Integration | P1 | FR-002-AC-9 | ✅ |
| TC-080 | The `table_row` locators whose first column is a model-table key are exactly the seven FR-006 declares, with their sections, columns within the table's set, `required` flags, and `min_rows: 1` | Unit | P0 | FR-006-AC-1 | 🚧 update executable evidence for business #62 |
| TC-088 | Every model-table locator declares `assert.optional_columns` — an explicit expected failure while `agent-ix/filament-core-service#31` is open | Unit | P1 | FR-006-CON-1 | 🚧 blocked on filament-core-service#31 |
| TC-081 | Each model-table template extracts one entry per row in order without errors. The OrderLifecycle `place` transition carries the qualified OrderPlaced target. | Integration | P0 | FR-006-AC-2 | ✅ Quire 0.67.1 |
| TC-082 | The declared-model fixture extracts supertypes, `abstract`, field presence, subsets, redefines, one operation frame with its `Modifies:`, `Creates:` and `Deletes:` lines, its `pre`/`post` lines, and the transition guard and emits | Integration | P0 | FR-006-AC-3 | ✅ |
| TC-083 | Each model-table negative fixture fails with its `expect:` code and every declared model-table locator has one | Integration | P0 | FR-006-AC-4 | ✅ |
| TC-084 | Every template and fixture `filament` fence is valid Filament (qualified enum values, `present()` on `0..1` fields only, declared fields, names that state the check, invariants that hold in every state) and every `Emits`/`Consumes`/`Creates:`/`Deletes:` name resolves; mechanical check is `agent-ix/quire-spec-language#133` | Inspection | P1 | FR-006-AC-8 | ✅ |
| TC-085 | The population fixture validates and extracts one member per `## Members` row with its type, plus the population's frontmatter `extent`; a repeated `Type` and the retired table with `Type` and `Extent` columns are refused | Integration | P0 | FR-006-AC-6 | ✅ |
| TC-086 | The manifest declares `specializes` as a structural edge with inverse `generalizes`, admitted by every field-bearing type | Unit | P1 | FR-006-AC-7 | ✅ |
| TC-087 | Template clauses are `filament` with no advisory; no template carries `ocl` or a model-section diagram, and its operation contract lines are `Pre:`/`Post:` (the `state_machine` template writes a `Post:` line) | Integration | P1 | FR-006-AC-5 | ✅ |
| TC-089 | `semantic.mappings` includes both relationship tokens. Only `domain`, `entity`, `aggregate_root`, `process` and `repository` declare the locator, admitting optional trailing `Source Multiplicity` with no `min_rows`. The registry covers every allowed verb with the declared category and inverse. | Unit | P0 | FR-007-AC-1 | ✅ |
| TC-090 | Each template table yields complete located rows. Both Order forms retain the `placed` row at `0..1` and its qualified target in `record.emits`. An explicit OrderLine source bound `1..1` survives alongside target `0..*` at the full row span. | Integration | P0 | FR-007-AC-2, FR-007-AC-9 | ✅ Quire 0.67.1 |
| TC-091 | The entity relationships fixture validates and lowers every non-`specializes` entity verb, `composite` only for `contains` | Integration | P0 | FR-007-AC-3 | ✅ |
| TC-092 | All five invalid row cases yield one `semantic.invalid-model-cell` at their row on both surfaces, the specific reason, unavailable relations, and no lowered relation. The malformed OrderLine source bound has reason `source-multiplicity` and the full source row span. The inverse-verb message names `aggregates` and `aggregate_root_001`. | Integration | P0 | FR-007-AC-4 | ✅ |
| TC-093 | A header-only Relationships table validates and extracts `available` with empty `relations` | Integration | P0 | FR-007-AC-5 | ✅ |
| TC-094 | Only `Entity`, `AggregateRoot`, `Domain`, `Schedule` and `Process` declare generic `relations`. Both populated and header-only tables on a `value_object` fail with one `semantic.record-invalid` naming `relations` at the header and reason `unowned-relationships-table`. The artifact without the table validates. | Integration | P0 | FR-007-AC-6 | ✅ |
| TC-095 | A list-form Relationships section fails with `semantic.feature-not-extractable` at the list line; a prose-only section warns `semantic.relationships-no-block` at the heading | Integration | P0 | FR-007-AC-7 | ✅ |
| TC-096 | Through `validate_document`, a row targeting another artifact (`aggregate_root_999`) validates with one `semantic.unresolved-target` advisory at the row (`agent-ix/quoin#557`) | Integration | P1 | FR-007-AC-8 | ✅ |
| TC-097 | Typed `emits` and `persists` rows retain their full declarations while record projections hold the qualified targets. Header-only tables yield empty typed and projected arrays | Integration | P1 | FR-007-AC-9 | ✅ |
| TC-099 | The eleven declared kinds include the identity-free Population namespace with its Filament meaning and no construct member obligations | Unit | P0 | FR-008-AC-1 | ✅ |
| TC-101 | Per kind, `references` name only roles an object type of the manifest carries, never `*` or a type name | Unit | P0 | FR-008-AC-3 | ✅ |
| TC-103 | `ObjectFrontmatter.json` carries the segmented document id pattern; every object type references that frontmatter schema and has a required id locator without a second regex | Unit | P0 | FR-009-AC-1 | ✅ |
| TC-104 | `ObjectFrontmatter.json` accepts underscore and QSpec style hyphenated ids, refuses malformed ids, every template and fixture frontmatter validates, and a composed `FR` artifact with `object: enumeration` accepts `FR-271` | Integration | P0 | FR-009-AC-2 | ✅ |
| TC-105 | Every template validates with its current id and a well-formed hyphenated id, while a repeated hyphen is refused by its frontmatter schema | Integration | P0 | FR-009-AC-3 | ✅ |
| TC-111 | Every top-level key of every record schema is allowed for its own object type (`members` only on `aggregate_root` and `population`), none declares `owner` or `ubiquitous_language`, `Domain` declares `relations` and no `members`, `Process` declares `states` | Unit | P0 | FR-010-AC-1 | ✅ |
| TC-112 | `Process` `states` validate and a value-less entry fails; `Domain` `relations` validate and `members` or `ubiquitous_language` fail | Unit | P0 | FR-010-AC-2 | ✅ |
| TC-113 | The manifest names `record-sections`, `event` declares the optional `source` locator, and the event template's inline aggregate artifact ID extracts as the qualified `record.source`. | Integration | P0 | FR-010-AC-3 | ✅ |
| TC-114 | `nested_entity` `## Parent` stays a required prose locator and no template authors `## Owner`, `## Extent`, `## Emits` or `## Persists` | Unit | P0 | FR-010-AC-4 | ✅ |
| TC-115 | Both aggregate templates project the same `lines` membership row and carry required singleton OrderStatus and Money fields. The obsolete aggregate Members table is refused at its header. | Integration | P0 | FR-010-AC-5 | ✅ |
| TC-116 | The `domain` template validates and authors default-bound membership rows for Order, Customer, and OrderLifecycle. | Integration | P0 | FR-010-AC-6 | ✅ |
| TC-125 | StateMachine validates an optional Identifier key. Quire extracts a documented `## State Field` value with its authored span and omits the key and span without the section. | Integration | P0 | FR-010-AC-8 | ✅ |
| TC-106 | The manifest `roles:` registry declares `aggregate-member` and `composite-owner`, each with a description, and each type carries the roles its references admit | Unit | P0 | FR-008-AC-5 | ✅ |
| TC-108 | `event`'s `construct:` declares `immutable: true`; every other of the ten kinds' `construct:` lacks the key | Unit | P0 | FR-008-AC-6 | ✅ |
| TC-109 | Each QSpec FR-208 refusal this module's record schema can express fails validation, and the same record without the refused form passes: an operation on `ValueObject`/`Event`; a `clauses` key or a non-empty operation `pre`/`post` on `Repository`; a `fields`, `operations` or `clauses` key on `Domain`; and no `repository` or `domain` `allowed_links` admits `specializes` | Unit | P0 | FR-008-AC-7 | ✅ |
| TC-110 | `entity` `references` admits `value_object`; `state_machine` `references` admits `entity` and `aggregate_root` | Unit | P0 | FR-007-AC-11 | ✅ |
| TC-118 | The manifest exports `variant_set` and `graph` with their `allowed_links` and reference-form `data_schema` | Unit | P0 | FR-011-AC-1 | ✅ |
| TC-119 | The `variants` locator declares the `Name`, `Payload`, `Description` table; the template and fixture validate and the list form is refused | Integration | P0 | FR-011-AC-2 | ✅ |
| TC-120 | The `graph` locator is a required mermaid block; the template and fixture validate and prose alone is refused | Integration | P0 | FR-011-AC-3 | ✅ |
| TC-121 | `VariantSet.json` and `Graph.json` accept the empty record, `clauses`, and (VariantSet) `variants`; both refuse `fields`, `operations`, `states` and `transitions` | Unit | P1 | FR-011-AC-4 | ✅ |
| TC-122 | Every required schema key is a member its construct requires, and the five constructs' keys stay required | Unit | P0 | FR-012-AC-1, FR-012-CON-1 | ✅ |
| TC-123 | A template missing a required member is refused as `semantic.record-invalid` naming that property. The strict indexed bundle validates intact and refuses each aggregate mutation. A state machine whose Operations holds only subsections validates. | Integration | P0 | FR-012-AC-2, FR-012-AC-3 | ✅ |
| TC-124 | A process receiver resolves to an imported `RoleSpec`; absent and empty receiver values remain valid, and wrong-kind or missing targets are refused | Integration | P0 | FR-013-AC-2..FR-013-AC-5 | ✅ Quire 0.67.1 |
| TC-075 | Every object type ships a typed schema a fixture reader can consume; an entity and an enumeration record are distinguishable by schema alone | Demonstration | P2 | StR-001-VC-3 | ✅ |
| TC-127 | The manifest exports `schedule` with its three edges, a `section_body` locator per typed value, and an optional `Timers` section on `process` | Unit | P0 | FR-014-AC-1, FR-014-AC-5, FR-014-CON-3 | ✅ |
| TC-128 | `Schedule.json` admits each time basis with its required values and refuses a broken typed value, relation count or timing invariant | Unit | P0 | FR-014-AC-2, FR-014-AC-3, FR-014-CON-1 | ✅ |
| TC-129 | `Process.json` admits optional `timers` whose value matches its kind, refuses a wrong kind, value or column, and still admits a process without timers | Unit | P0 | FR-014-AC-4, FR-014-CON-2 | ✅ |
| TC-130 | The schedule template, the elapsed-from-event fixture and the timers fixture validate and extract their typed values, relations and timer rows | Integration | P0 | FR-014-AC-4, FR-014-AC-6 | 🚧 the documents pass `quire validate --okf --strict` (quire 0.53.4, engine 0.63.5); the pytest row awaits a run with the quire wheel |
| TC-131 | The manifest lists its two module dependencies, and Quire loading the module with only those leaves no unknown edge type and only the link targets of co-installed modules unresolved | Integration | P0 | FR-003-AC-7 | ✅ |
| TC-132 | A process with an accountable role, a trigger and a hand-off test validates and extracts each part, and a process without them validates unchanged | Integration | P0 | FR-015-AC-1, FR-015-AC-4, FR-015-CON-1 | ✅ |
| TC-133 | An owner that is not a role or does not exist, a second owner, and a `uses` row to an entity are refused | Integration | P0 | FR-015-AC-2, FR-015-AC-3 | ✅ |
| TC-134 | Loading the process with its declared dependencies alone succeeds; it leaves no unknown role or edge type, and only the link targets of co-installed modules unresolved | Integration | P2 | FR-015-CON-2, FR-017-AC-2, FR-020-CON-1 | ✅ |
| TC-135 | The native sample names equal the manifest's object-type names and each reference resolves to a JSON object | Unit | P0 | FR-016-AC-1 | ✅ |
| TC-136 | `make native-lower` lowers every declaration, checks every sample and generates the Rust types (ignored by default) | Integration | P0 | FR-016-AC-2 | ✅ |
| TC-137 | `make native` leaves a verified bundle with one crate, one npm package, a Python wheel, its pinned codec wheel and `native-release.json` (ignored by default) | Integration | P0 | FR-016-AC-3 | 🚧 |
| TC-138 | The manual workflow defaults to reviewed draft promotion, retains explicit Linux build-only, and pins the producer used by that operation | Unit | P1 | FR-016-AC-4 | 🚧 |
| TC-139 | The npm module package has the same members before and after this requirement | Inspection | P1 | FR-016-CON-1 | ✅ |
| TC-140 | Draft promotion requires the matching tag and reviewed digest, then inspects the asset inventory with the separately pinned verifier before the contents-write publish step | Unit | P0 | FR-016-AC-4, FR-016-AC-5 | 🚧 |
| TC-141 | An entity with an accountable role validates and extracts the role, and an entity without one validates unchanged | Integration | P0 | FR-018-AC-1, FR-018-AC-4, FR-018-CON-1 | ✅ |
| TC-142 | An entity owner that is not a role or does not exist, and a second owner, are refused | Integration | P0 | FR-018-AC-2, FR-018-AC-3 | ✅ |
| TC-143 | A field that names a class carries it alone, in an entity, a value object, an aggregate root, a nested entity and an event; the same documents without the column give the same record | Integration | P0 | FR-019-AC-1, FR-019-AC-2, FR-019-CON-1 | ✅ |
| TC-144 | A class that does not exist and an artifact that is no class are refused at the row, and an event's payload type is not | Integration | P0 | FR-019-AC-3 | ✅ |
| TC-145 | A field names a role of its own beside the one role of its entity | Integration | P1 | FR-019-AC-4 | ✅ |
| TC-146 | The manifest declares the role `assessable`, and `process` alone carries it | Unit | P1 | FR-017-AC-1 | ✅ |
| TC-147 | With a stand-in for the other modules, a process that uses two systems, a data pipeline and a system connection, a process whose steps name them, a risk about a process, and a domain that owns two types of another module validate; a risk about a domain is refused | Integration | P0 | FR-017-AC-3, FR-020-AC-1, FR-020-AC-3, FR-022-AC-1 | ✅ |
| TC-148 | A `uses` row or a `Uses` cell to a record outside the list or to none, a cell with two records, and a `Workflow` table with a `Uses` column are refused | Integration | P0 | FR-020-AC-2, FR-020-AC-4 | ✅ |
| TC-149 | Extraction returns what each step uses, with the place of each link | Integration | P0 | FR-020-AC-3 | ✅ |
| TC-150 | A path query leads from a system and a pipeline to the processes that use them, and from a population to the domain that contains it and the system linked to it | Integration | P0 | FR-020-AC-5, FR-022-AC-3 | ✅ |
| TC-151 | A process with either step table and a `Compensations` table validates and extracts each row in order; the process template, with a compensation step and no such table, extracts none | Integration | P0 | FR-021-AC-1, FR-021-AC-3, FR-021-CON-1 | ✅ |
| TC-152 | A `Compensations` row without `Undoes`, a cell that is no step name, a list, and a table without a compensation step are refused; a section in prose is reported | Integration | P0 | FR-021-AC-2, FR-021-AC-3 | ✅ |
| TC-153 | A population extracts the types of another module under that module's package, and a name that nothing declares is reported | Integration | P0 | FR-022-AC-1, FR-022-AC-2 | ✅ |
| TC-154 | Without the module that declares `data_classification`, strict validation reports the class document as an unknown type and says nothing about the field that names it | Integration | P1 | FR-019-CON-2 | ✅ |
| TC-155 | A process with each criticality validates, and only a critical one without a recovery plan is reported | Integration | P0 | FR-024-AC-1, FR-024-AC-3, FR-024-CON-1 | ✅ |
| TC-156 | Another criticality value is refused | Integration | P0 | FR-024-AC-2 | ✅ |
| TC-157 | A complete recovery plan that continues a critical process removes the finding and a draft does not | Integration | P0 | FR-024-AC-3 | ✅ |

## Test Environment

Since 2026-12-20 the tests are Rust (`cargo test`) and every row that names
Quire runs the Quire CLI FR-005 Inputs pins (`tools/package.json`, installed by
`make modules`) over the fixture corpus in `tests/fixtures/`: `corpus` runs
`quire validate --okf --strict` over `valid/` and each `invalid/<case>/`,
`templates` covers the shipped templates, and `records` checks
`quire extract --semantic`. The suite **fails** rather than skips when the CLI
is absent, so no row here can be reported green without the engine under
test. Rows that validated hand-built records against the schemas with Python
`jsonschema`, and the wheel, emitter-mutation and lockfile rows, ran in the
removed pytest suite; where Quire can observe the rule, an invalid case now
carries it, and the remaining rows keep their last recorded status.
A Relationships table whose columns do not match the locator assert reports that
assert error twice (`agent-ix/quire-rs#441`); FR-007 tests pin no such error list.

Rows over the declaration-record keys (`members`, `vocabulary`,
`emits`, `persists`, `source`, `states`, `transitions`, `steps`, `values`,
`relations`) are verified against hand-built records — TC-036, TC-037, TC-041
and TC-112 in particular — and their tests say so; they are schema evidence. The
extracted model tables are verified separately against the record's `model`
(TC-081..TC-083, TC-085), and the extracted `relations` against the `## Relationships` rows (TC-090..TC-096).

## Coverage Gaps

Every criterion, constraint, and metric above has a row. Two evidence-plan
artifacts are absent and are carried by the plan, not by this matrix: no
`SuiteRegistry` document declares a producer for the `Unit`, `Integration`,
`Snapshot`, and `Manual` evidence kinds, and no `Inspections` document exists
to discharge the `Inspection`/`Manual`/`Demonstration` rows (TC-005, TC-006,
TC-017, TC-018, TC-027, TC-058, TC-070, TC-075, TC-084). Rows remain `🚧` until the
implementation lands a tagged test for them.
