---
id: FR-016
title: "Package native declarations with each module release"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-business/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-business/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/filament-core-data/FR-191"
    type: "depends_on"
---
# FR-016: Package native declarations with each module release

## Description

A project written in Rust, TypeScript or Python needs the object types of a
module release as types it can install. This module SHALL supply what the
`module-package` tool of filament-core-data FR-191 needs to build and check
those packages from a release. Publishing them is outside this requirement.

## Inputs

- The module's npm archive, and for a published release its registry record.
- `native/declarations.json`: the schema providers and one sample record for
  each object type.
- The filament-core-data commit that the `Makefile` pins as `FCD_REV`.

## Outputs

- A bundle in `dist/native/`: a Rust crate, an npm package, a Python wheel with
  the Pydantic v2 and dataclass profiles, and `native-release.json`.

## Behavior

- `native/declarations.json` SHALL name one sample record for each object type in the manifest, and no other.
- Each sample record SHALL be a JSON value that the object type's schema accepts.
- `make native-setup` SHALL build the packing tool from filament-core-data at `FCD_REV`.
- `make native-lower` SHALL run the tool's declarations check on this module.
- `make native` SHALL build and verify a bundle from a pack of the working tree.
- `make native-check RELEASE_VERSION=X.Y.Z` SHALL build and verify a bundle from the published npm archive of that version.
- The release workflow SHALL run only when started by hand.
- The release workflow SHALL pass the compiler commit that the `Makefile` pins.
- The `make` targets and the workflow SHALL publish nothing.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-016-CON-1 | The npm module package SHALL gain and lose no member through this requirement. | Compatibility | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-016-AC-1 | The sample names equal the manifest's object-type names, and each sample reference resolves to a JSON object. | Test |
| FR-016-AC-2 | `make native-lower` succeeds: every declaration lowers, every sample passes its schema and the Rust types are generated. | Test |
| FR-016-AC-3 | `make native` leaves a verified bundle in `dist/native/` holding one crate, one npm package, one wheel and `native-release.json`. | Test |
| FR-016-AC-4 | The workflow has only a `workflow_dispatch` trigger and passes the `FCD_REV` of the `Makefile`. | Test |

## Dependencies

- **Upstream**: [FR-002](./FR-002-emitted-json-schemas.md); filament-core-data FR-155 and FR-191 (`ix://agent-ix/filament-core-data/FR-191`)
- **Downstream**: the reusable workflow `release-native-declarations.yml` of `agent-ix/nodejs-actions`

## Release limits

A published build also requires a pinned presence codec wheel, and a checkout
at the commit that release was published from. Until a codec wheel is pinned in
`native/declarations.json`, the tool refuses a published build and only local
bundles can be made. The target list of the manifest (FR-003) does not name the
native languages until packages of this module are published.
