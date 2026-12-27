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
those packages from a release. A reviewed versioned bundle SHALL be distributed
as GitHub Release assets; the Rust crate, TypeScript package and Python wheel
are downloadable assets rather than language-registry publications.

## Inputs

- The module's npm archive, and for a published release its registry record.
- `native/declarations.json`: the schema providers and one sample record for
  each object type, plus the pinned platform codec wheel required by the
  published-build guard.
- The filament-core-data commit that the `Makefile` pins as `FCD_REV`.
- For release promotion, the reviewed SHA-256 of `native-release.json` and the
  source release version/tag.

## Outputs

- A bundle in `dist/native/`: a Rust crate, a TypeScript package archive, a
  Python wheel with the Pydantic v2 and dataclass profiles, the pinned platform
  codec wheel, and `native-release.json`.
- The same versioned assets on the matching GitHub Release after the
  metadata-only publication inspection succeeds.

## Behavior

- `native/declarations.json` SHALL name one sample record for each object type in the manifest, and no other.
- Each sample record SHALL be a JSON value that the object type's schema accepts.
- `make native-setup` SHALL build the packing tool from filament-core-data at `FCD_REV`.
- `make native-lower` SHALL run the tool's declarations check on this module.
- `make native` SHALL build and verify a bundle from a pack of the working tree.
- `make native-check RELEASE_VERSION=X.Y.Z` SHALL build and verify a bundle from the published npm archive of that version.
- `native-release.json` SHALL identify the exact three package archives and
  codec wheel by SHA-256. All four assets SHALL be present in the bundle output.
- The manually dispatched release workflow SHALL default to the explicit
  `promote-draft` operation. It SHALL require a reviewed manifest
  digest and SHALL run only from the matching `vX.Y.Z` module tag. It SHALL
  download the already staged draft assets and invoke the Rust
  `module-package inspect-publication` command with the digest, release
  version, module tag commit and producer compiler commit.
- The promotion operation SHALL build its metadata inspector from the
  separately pinned `VERIFIER_REVISION`, distinct from the producer's
  `FCD_REV`. It SHALL not run the generator, unpack or execute platform-bound
  assets on its Ubuntu runner.
- The workflow SHALL publish the draft only when typed metadata inspection
  accepts the exact package and codec asset inventory. The `make` targets
  SHALL publish nothing; the workflow SHALL publish only the already staged
  GitHub Release assets and SHALL not publish generated packages to npm,
  crates.io or PyPI.
- The explicit `build-only` operation SHALL retain the Linux reusable build
  and workflow artifact for a release whose pinned codec wheel matches the
  Linux runner. It SHALL not be used as runtime evidence for a Darwin-pinned
  release.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-016-CON-1 | The npm module package SHALL gain and lose no member through this requirement. | Compatibility | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-016-AC-1 | The sample names equal the manifest's object-type names, and each sample reference resolves to a JSON object. | Test |
| FR-016-AC-2 | `make native-lower` succeeds: every declaration lowers, every sample passes its schema and the Rust types are generated. | Test |
| FR-016-AC-3 | `make native` leaves a verified bundle in `dist/native/` holding one crate, one TypeScript package archive, one Python wheel, its produced codec wheel and `native-release.json`. | Test |
| FR-016-AC-4 | Manual dispatch defaults to `promote-draft`; the workflow requires the reviewed manifest digest and matching module version tag before invoking metadata inspection. Explicit `build-only` retains the Linux reusable build only for a matching Linux codec pin. | Test (TC-138, TC-140) |
| FR-016-AC-5 | The matching-tag promotion job passes the reviewed digest and module/compiler identities to the inspector built from `VERIFIER_REVISION`, then runs its only contents-write promotion step after inspection. | Test (TC-140); inspector refusals are verified by the FCD publication tests. |

## Dependencies

- **Upstream**: [FR-002](./FR-002-emitted-json-schemas.md); filament-core-data FR-155 and FR-191 (`ix://agent-ix/filament-core-data/FR-191`)
- **Downstream**: the module's versioned GitHub Release and consumers that download its native assets.

## Release limits

A published build requires the exact platform codec wheel pinned in
`native/declarations.json` and a checkout at the module release tag. The
current pin identifies Darwin arm64 / CPython 3.13 output. A build-only Linux
run applies only with a matching Linux codec pin; it is not evidence for this
Darwin release. The versioned asset set does not claim that generated package
archives are published to language registries; the GitHub Release is their
distribution route. The bundle's platform identity is the codec wheel
recorded by `native-release.json`.
