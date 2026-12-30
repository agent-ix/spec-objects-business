---
type: master-requirements
name: spec-objects-business
org: agent-ix
component_type: filament-module
implementation_language: typespec
tags:
  - filament-module
  - ddd
  - object-types
depends_on: []
standards_alignment:
  - iso-iec-ieee-29148
relationships:
  - target: "ix://agent-ix/filament-core-service/FR-035"
    type: "depends_on"
    cardinality: "1:1"
  - target: "ix://agent-ix/filament-core-data/FR-031"
    type: "depends_on"
    cardinality: "1:1"
  - target: "ix://agent-ix/quoin/FR-070"
    type: "depends_on"
    cardinality: "1:1"
  - target: "ix://agent-ix/quire-rs/FR-069"
    type: "depends_on"
    cardinality: "1:1"
security_critical: false
---
# Master Requirements Specification

## Purpose

This document specifies the requirements for `spec-objects-business`, a Filament
Module that contributes tier-2 business ObjectTypes for DDD modelling. DDD-driven
specs need extractable graph entities for domains, entities, value objects,
aggregates, repositories, events, processes, and state machines; this module
ships those ObjectTypes (with their templates and schemas) so that authors,
reviewers, and agent generators share one authoritative definition of what the
module activates against `filament-core`.

## Scope

### In Scope

- The Module manifest (`spec_objects_business/manifest.yaml`) and the tier-2
  business ObjectTypes it contributes for DDD modelling.
- The functional requirement that the manifest activates idempotently against
  `filament-core-service`, and the integration test that verifies it.
- The semantic-module contract (issue #4): a TypeSpec source importing
  `@agent-ix/semantic-core`, the emitted JSON Schema per object type
  shipped under `spec_objects_business/schemas/`, the manifest `semantic`
  block with reference-form `data_schema`, and the templates rewritten as
  executable typed fixtures with negative counterparts.
- The object-type model tables (values, states, transitions, steps, members,
  vocabulary) declared as manifest `table_row` locators, and the mapping
  tokens for generalization, abstract types, field presence, subsetting,
  redefinition, and operation effect frames, which Quire extracts as the
  manifest directs and refuses where the manifest is silent.

### Out of Scope

- The behaviour of `filament-core-service` itself, referenced here only by the
  relationship to its manifest schema (FR-035).
- Deployment topology and cluster infrastructure, which live in the operating
  environment rather than this specification.
- The generation of Rust, TypeScript and Python types for the business types,
  which belongs to the filament-core-data compiler (FR-016 packages its output
  with each module release and commits none of it), and their publication; the
  semantic-core language packages are `agent-ix/filament-core-data#11`.
- Extraction of the record keys into the record from Markdown: the schemas
  declare them as optional so the engine can fill them without a schema
  change. Each key has one owner (FR-010, quoin FR-123): model entries are
  copied by quire-rs, `emits` and `persists` derive from FR-007
  `## Relationships` rows, event `source` is read from `## Source`, and the
  nested-entity `owner` and domain `ubiquitous_language` are not record keys.
- Extraction of inline Filament expressions in a transition `Guard` or an
  operation's `Pre:`/`Post:` lines (quire-rs FR-071, FR-075); the schemas admit
  the records it emits (`guardExpression`, `operationExpressions`).
- Checking `filament` fence expressions mechanically: `agent-ix/quire-spec-language#133`.
  Clause validity is an Inspection (FR-006-AC-8) until that checker exists.
- Naming what a module load refused: `agent-ix/quire-rs#221` (an unknown
  manifest key empties the model silently) and `agent-ix/quire-rs#394`.
  FR-003-AC-6's "naming the key or the path" half is blocked on them and is
  carried as an explicit expected failure.
- Resolving a reference-form `data_schema` into a stored snapshot at
  activation: `agent-ix/filament-core-service#23`. Until it lands the service
  stores the reference verbatim, which is what FR-001-AC-4 and IT-001-SC-03
  assert.
- Editing any corpus repository or vendored fixture; the legacy-form sweep and
  corpus promotion (`agent-ix/quoin#291`).
- Application database schema generation: none is produced by these schemas.

## System Overview

### System Description

`spec-objects-business` is a data-only npm package that publishes a Filament
Module: a manifest declaring the tier-2 ObjectTypes for business / DDD
modelling, the JSON Schemas emitted from TypeSpec on `@agent-ix/semantic-core`,
and templates. It ships no runtime code. The
manifest is activated against `filament-core-service` over its HTTP API, which
registers the declared archetypes, object types, grammars, and artifact types.

### Intended Users

The Filament platform (which activates and serves the contributed ObjectTypes),
spec authors (who model domains using them), and agent CLI generators such as
`minijinja-cli` (which produce artifacts from the shipped templates and schemas).

## Requirements Architecture

The requirement classes that make up this specification trace from the
stakeholder need for extractable DDD graph entities (`stakeholder/`) through
the maintainer's story of declaring those types against semantic-core
(`usecase/`) to the functional requirements (`functional/`): FR-001 activates
the manifest against `filament-core`; FR-002 emits the schemas; FR-003
declares the semantic contract in the manifest; FR-004 fixes each type's
role-distinct schema; FR-005 makes the templates executable fixtures; FR-006
declares the object-type model tables the engine extracts; FR-007 declares the
`## Relationships` table and the edge verbs its rows use; FR-008 declares each
object type's semantic IR construct; FR-009 admits segmented document ids; FR-010 gives every record key one owner; FR-011 adds the closed-union and graph object types; FR-012 requires a record key in the schema exactly where its construct requires the member; FR-013 declares an optional typed receiving role on each process step. FR-014 adds the `schedule` object type and an optional process `## Timers` table. FR-016 packages the object types as native declaration packages with each module release. FR-017 lets compliance records of other modules name a process. FR-018 lets an entity name the role that answers for it. FR-019 lets a field name the classes of the data it holds. FR-020 lets a process and its steps name the systems they use. FR-021 names the step that a compensation takes back. FR-022 lets a domain own the records of a type that another module declares. Integration tests in
`integration/` verify the activation and Quoin-install boundaries; the third
external boundary, the Quire engine (loader, extraction, record surface), has
no IT artifact of its own — the FR-003 and FR-005 test harness is this
module's Quire contract test, and the Quire CLI version is pinned once in FR-005
Inputs. The Test Matrix in `tests.md` records every criterion's test case.

## References

- ISO/IEC/IEEE 29148 — Requirements engineering.
- This module's source repository and `manifest.yaml`.
- `filament-core-service` FR-035 (Module Manifest Schema), the upstream
  specification this module's manifest conforms to.
- `agent-ix/filament-core-data` FR-031..FR-034 (semantic-core grammar,
  scalars, JSON Schema projection, lowering) and ADR-0005 (TypeSpec source).
- `agent-ix/quoin` FR-070..FR-075 (semantic-module contract, mappings,
  `data_schema` references, legacy forms, package manifests).
- `agent-ix/quire-rs` FR-069..FR-072 (contract at load, typed Properties,
  clauses and operations, extraction surface) and FR-075 (model features).
