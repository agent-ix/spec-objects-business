---
id: FR-003
title: "Declare the semantic-module contract in the manifest"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-070"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-073"
    type: "depends_on"
---
# FR-003: Declare the semantic-module contract in the manifest

## Description

`spec_objects_business/manifest.yaml` SHALL carry the quoin FR-070 `semantic`
block and reference every exported object type's emitted schema by path
(quoin FR-073), so that Quoin verifies the shipped schemas at install and
Quire validates every declaration record against them.

## Inputs

- The emitted schemas of [FR-002](./FR-002-emitted-json-schemas.md).
- The module-manifest schema with the `semantic` block, as filament-core-service
  applies it at activation and as Quoin and Quire apply it at install and load.
  Those consumers are the oracle for this manifest.

## Outputs

- `manifest.yaml` with a `semantic` block, and reference-form
  `data_schema` on every exported object type.

## Behavior

- The manifest `semantic` block SHALL carry exactly the nine admitted keys: `contract_version: 1.0.0`, `package: agent-ix/spec-objects-business`, `exports` listing every object type that ships a schema, `imports: {agent-ix/spec-artifacts-process: 0.3.0}`, `import_types: {agent-ix/spec-artifacts-process: [RoleSpec]}`, `targets: [json-schema, markdown]`, `mappings: [typed-table, sysml-fence, generalization, abstract-types, presence, subsetting, redefinition, effect-frames, relationships, located-relationships, record-sections]`, `compatibility_posture: strict`, and `legacy_forms: warning`.
- `semantic.exports` SHALL name every object type: `domain`, `entity`, `value_object`, `aggregate_root`, `nested_entity`, `repository`, `event`, `state_machine`, `process`, `enumeration`, `population`, `variant_set`, `graph`, `schedule`.
- The manifest's top-level `depends_on`, apart from the `semantic` block, SHALL list `spec-artifacts-iso` at `^0.3.0` and `spec-artifacts-process` at `^0.3.0`, and no other module. `spec-artifacts-iso` declares the roles `domain-object`, `persistable`, `event-like` and `measurable` that this module's object types carry or link to. `spec-artifacts-process` declares the imported `RoleSpec`.
- `spec-objects-architecture`, `spec-objects-enterprise` and `spec-objects-governance` SHALL NOT appear in `depends_on`, because each depends on this module, directly or through another of them. Architecture declares the `data_schema` and `action` types that `repository` and `process` may link to. A registry that also loads architecture resolves both targets. The targets of a process's `uses` ([FR-020](./FR-020-process-names-the-systems-it-uses.md)) belong to modules that depend on this one, and resolve when those are loaded. Enterprise owns the `core_record` profile.
- `compatibility_posture` SHALL be `strict`, because the declared model-table sections refuse every form the manifest does not declare, which is a breaking change for an artifact authoring one of those sections in another form; `additive` would misstate that, and `declared-lossy` names lossy mappings, which this module declares none of.
- No exported object type SHALL carry an inline `data_schema`.
- The six quire-rs FR-075 tokens `generalization`, `abstract-types`, `presence`, `subsetting`, `redefinition`, and `effect-frames` SHALL gate extraction of their forms; `typed-table` and `sysml-fence` SHALL name the two Properties forms as quoin mapping ids. The FR-075 tokens name: `generalization` the frontmatter `specializes` relationship, `abstract-types` the frontmatter `abstract` flag, `presence`, `subsetting`, and `redefinition` the Properties `Presence`, `Subsets`, and `Redefines` columns, and `effect-frames` the operation `Modifies:`, `Creates:`, and `Deletes:` lines. Quire refuses a `specializes`, `abstract`, `Presence`, `Subsets`, `Redefines`, `Modifies:`, `Creates:`, or `Deletes:` form whose token the block does not name with `semantic.feature-not-extractable`. The quoin FR-104 token `relationships` gates the FR-007 `## Relationships` table. The quire-rs FR-076 token `located-relationships` selects the 0.5.0 carrier for those rows. The quoin FR-121 token `record-sections` gates the event `## Source` section (FR-010).
- The `properties` string locator (`section_body` after `Properties`) on `entity` and `value_object` SHALL stay in place, so the untyped `properties` string continues to be yielded beside the semantic record.
- The manifest SHALL load through Quire's registry loader with no `ArchetypeLoadFailure` for any object type.
- A refused schema drops that object type alone, while a manifest key the loader cannot parse (an unknown `semantic` key) drops every object type of the module, so a consumer sees the module as absent. Both refusals are silent — no diagnostic names the offending key or path — which `agent-ix/quire-rs#221` records as engine defects; the naming half of FR-003-AC-6 is blocked on them and is verified as an explicit expected failure rather than dropped.
- The manifest SHALL install through `quoin module install path:<module dir>` with no `semantic.*` error diagnostic.
- When the install has completed, `quoin module` SHALL list `spec-objects-business`.
- If Quoin or Quire rejects the manifest, then this module SHALL correct its own manifest or schemas rather than relax the contract keys, or the `$id` rules to make a consumer accept them.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-003-CON-1 | The `semantic` block SHALL contain no key outside the admitted list. Quire's loader refusal of an unknown key is verified here (FR-003-AC-6); Quoin's refusal is the neighbour's own obligation (quoin FR-070) and is assumed, evidenced only by the clean install of IT-002. | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-003-AC-1 | The loaded `semantic` block equals the nine admitted keys with the values above, and `exports` equals the object-type names. | Test |
| FR-003-AC-2 | For every exported type, `data_schema` is the reference form, and the referenced file exists. | Test |
| FR-003-AC-4 | The Quire CLI loads the module with every archetype, and strict validation of a corpus holding every template reports no `semantic.*` load failure (amended 2026-12-20: was the Python `quire.Registry.load_from` and `validate_document` API). | Test |
| FR-003-AC-5 | `quoin module install path:<module dir>` exits zero and `quoin module` lists `spec-objects-business`; the previously installed entry is restored afterwards. | Demonstration |
| FR-003-AC-6 | A manifest copy whose `semantic` block gains a key `foo` is refused by Quire's loader naming `foo`. | Test |
| FR-003-AC-7 | The manifest's `depends_on` is exactly the two entries above. With only this module named and the upstream modules installed on the module path, `quire relations` loads the declared dependencies and reports no unknown edge type for this module. The only unresolved link targets of this module are `action` and `data_schema` from the co-installed Architecture module and the three targets of `uses` ([FR-020](./FR-020-process-names-the-systems-it-uses.md)). | Test |

## Dependencies

- **Upstream**: [FR-001](./FR-001-module-manifest-activates.md), [FR-002](./FR-002-emitted-json-schemas.md); quoin FR-070/FR-073 (`ix://agent-ix/quoin/FR-070`, `ix://agent-ix/quoin/FR-073`); quire-rs FR-069 (`ix://agent-ix/quire-rs/FR-069`)
- **Downstream**: [FR-005](./FR-005-executable-skeletons.md), [FR-006](./FR-006-model-table-locators.md), [FR-007](./FR-007-relationships-table.md), [IT-002](../integration/IT-002-quoin-module-install.md)
