---
id: FR-002
title: "Emit the module's JSON Schemas from a TypeSpec package importing semantic-core"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/filament-core-data/FR-033"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-business/FR-004"
    type: "depends_on"
---
# FR-002: Emit the module's JSON Schemas from a TypeSpec package importing semantic-core

## Description

The module build SHALL emit one JSON Schema 2020-12 document per business
object type from a TypeSpec source that imports `@agent-ix/semantic-core`, using the official `@typespec/json-schema` emitter at a pinned
toolchain, into `spec_objects_business/schemas/`, so that the shipped schema
is the compiled one and any drift between source and shipped bytes fails the
build.

## Inputs

- `typespec/main.tsp`: namespace `AgentIx.SpecObjects.Business`, decorated
  `@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-objects-business/")`
- `@agent-ix/semantic-core` from GitHub Packages (`FieldDecl`, `TypeRef`,
  `Multiplicity`, `ConstraintDecl`, `RelationDecl`, `OperationDecl`,
  `ClauseRef`, `EnumValue`, `KernelScalar`, `Identifier`, `SemanticId`).
- The selectable located relationship carrier from
  [filament-core-data #398](https://github.com/agent-ix/filament-core-data/pull/398)
  at Git revision `58bee309d8087921d0401c8225c62ac95d794a2d`. Its
  `RelationDecl.json` and `RelationSourceSpan.json` use semantic-core 0.5.0
  IDs and reference shared grammar documents at 0.4.4. Quire embeds those
  documents. `make semantic-install` fetches the exact provider Git objects
  into the ignored `node_modules/.cache/semantic-relation-provider.git`
  directory after installing the TypeSpec toolchain. Offline schema tests read
  those resources from the pinned commit in that cache.
- `scripts/generate-schemas.mjs` (the generator) and `scripts/stage-npm.mjs`
  (the npm staging script), both Node built-ins only.
- Node 20 or later, the runtime `@typespec/compiler` requires.

## Outputs

- `spec_objects_business/schemas/<Model>.json`, one per model of the module
  namespace, rendered as two-space JSON with a trailing newline.

## Behavior

- `make schemas` SHALL run `node scripts/generate-schemas.mjs`.
- The generator SHALL compile `typespec/` with `tsp compile`, keep only the emitted files whose `$id` starts with the module base, and discard the re-emitted semantic-core files.
- If the emitter leaves any `$id` or `$ref` relative, then the generator SHALL rewrite it to `<base><file>` (module models) or `https://schemas.agent-ix.org/semantic-core/<version>/<file>` (semantic-core models), where `<version>` is the exact `@agent-ix/semantic-core` version pinned in `package.json`.
- If `tsp compile` fails or emits no module model, then the generator SHALL exit non-zero without touching the committed output.
- If `node` is older than 20 or `tsp` is not resolvable, then the generator SHALL exit non-zero naming the required Node version or the missing binary.
- In `--check` mode the generator SHALL write no file under `spec_objects_business/schemas/`.
- Every emitted schema SHALL declare `$schema: https://json-schema.org/draft/2020-12/schema` and `$id: https://schemas.agent-ix.org/agent-ix/spec-objects-business/<Model>.json`.
- Each emitted `$ref` SHALL name a shipped sibling or the npm-pinned semantic-core grammar, except for the four relationship item references in FR-007. Those four SHALL name the exact `https://schemas.agent-ix.org/semantic-core/0.5.0/RelationDecl.json` carrier.
- `make schemas-check` SHALL run the generator with `--check`.
- `make lint` SHALL run `make schemas-check`, so a `typespec/` edit that was never regenerated fails before push rather than at review.
- If any emitted file differs from the committed output, or a committed file under `spec_objects_business/schemas/` is stale (it has no emitted counterpart in this run), then the check SHALL exit non-zero naming each such file.
- If nothing differs, then the check SHALL exit zero.
- The generator SHALL write files under `spec_objects_business/schemas/` only.
- The Python package SHALL include `spec_objects_business/schemas/*.json` in the wheel and sdist.
- The repository SHALL mark `*.json` and `*.tsp` as `eol=lf` in `.gitattributes`.
- `scripts/stage-npm.mjs` SHALL copy `schemas/` beside `manifest.yaml` at pack time, so the npm tarball ships the schemas the manifest references.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-002-CON-1 | The build SHALL use the official `@typespec/json-schema` emitter only; no custom emitter and no hand-edited emitted file. | Architecture | Inspection |
| FR-002-CON-2 | The repository SHALL carry no `.npmrc`, no `file:` or `link:` dependency, and no upper version bound on the TypeSpec toolchain beyond the exact pin. | Packaging | Inspection |
| FR-002-CON-3 | Emission SHALL be deterministic: two runs over one source produce byte-identical files. | Integrity | Test |
| FR-002-CON-4 | `package-lock.json` SHALL resolve every public package from `registry.npmjs.org`; `@agent-ix/semantic-core` is published to GitHub Packages (`npm.pkg.github.com`) and the lockfile resolves it from there. | Packaging | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-002-AC-2 | Every shipped schema declares the 2020-12 `$schema` and the `$id` `https://schemas.agent-ix.org/agent-ix/spec-objects-business/<Model>.json` matching its file name. | Test |
| FR-002-AC-3 | Every shipped `$ref` resolves offline to a shipped sibling or the npm-pinned grammar. Domain, Entity and AggregateRoot `relations` and AggregateRoot `members` each reference the exact 0.5.0 carrier, whose transitive references resolve from the same pinned provider. | Test |
| FR-002-AC-4 | `make schemas-check` on the committed tree exits zero; after one byte of any shipped schema is changed, it exits non-zero naming that file. | Test |
| FR-002-AC-6 | The wheel built by `make build` contains `spec_objects_business/schemas/<Model>.json` for every exported model. | Test |
| FR-002-AC-7 | The npm tarball produced by `npm pack` contains `manifest.yaml` and a sibling `schemas/<Model>.json` for every exported model, so a manifest-relative `schema:` path resolves inside the tarball. | Test |
| FR-002-AC-9 | `make schemas-check` on a committed tree carrying an extra `spec_objects_business/schemas/Stale.json` with no emitted counterpart exits non-zero naming that file, and writes nothing. | Test |

## Dependencies

- **Upstream**: [US-001](../usecase/US-001-declare-business-objects-against-semantic-core.md); semantic-core FR-033 (`ix://agent-ix/filament-core-data/FR-033`); the generation pattern of `packages/semantic-core/scripts/generate.mjs` in filament-core-data
- **Upstream (models)**: [FR-004](./FR-004-role-schemas.md) declares the models this build emits
- **Downstream**: [FR-003](./FR-003-semantic-manifest-contract.md)
