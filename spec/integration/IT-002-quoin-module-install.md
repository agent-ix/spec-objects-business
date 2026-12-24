---
id: IT-002
title: "Module installs into Quoin with the semantic contract"
type: IT
relationships:
  - target: "ix://agent-ix/spec-objects-business/FR-003"
    type: "verifies"
---
# IT-002: Module installs into Quoin with the semantic contract

## Objective

Verify the boundary between this module's shipped directory and the Quoin
module installer: `quoin module install path:<dir>` SHALL accept the
`semantic` block, resolve every reference-form `data_schema`, verify every
`$ref`, derive the package manifest, and list the module. Without
this test, a module that Quire accepts but Quoin refuses would ship.

## Target Integration

The system under test is `spec_objects_business/` as consumed by a Quoin
that supports the semantic installer (FR-070,
FR-073, FR-075). The integration type is a local CLI invocation over the
filesystem; no network read is involved.

## Preconditions

A Quoin that supports the semantic installer is available. The opt-in runner
uses a disposable home and configuration root. It installs the pinned Process
test module as local input for the declared semantic import. The runner
records the module listing in that home and checks that the prior
`spec-objects-business` entry can be restored before replacing it.

## Inputs

The module directory `spec_objects_business/` from this branch, containing
`manifest.yaml`, `schemas/`, and `templates/`.

## Test Procedure

1. Record `quoin module` output before the install.
   - IT-002-SC-01: the listing is captured, including any existing
     `spec-objects-business` entry.
2. Run `quoin module install path:<scratch>/spec_objects_business` on a copy
   of the shipped directory.
   - IT-002-SC-02: exit code 0 and no `semantic.*` diagnostic at `error` severity.
3. Run `quoin module`.
   - IT-002-SC-03: the listing contains `spec-objects-business` sourced from
     the path.
4. Inspect the installed module root.
   - IT-002-SC-04: `semantic/package-manifest.json` exists with
     `package.identity` `agent-ix/spec-objects-business` and one export per
     `semantic.exports` entry.
5. Restore the prior state unconditionally, whether or not steps 2–4 passed:
   re-install the recorded source and ref, or remove the module if none was
   installed before and one is now present.
   - IT-002-SC-05: the listing has the same entries and stable fields
     (`source`, `ref`, `sha`, `resolvedPath`, and `targetPath`) as step 1.
   - IT-002-SC-06: the restore step runs even when an earlier step failed.
     A failed restore command fails the roundtrip.

## Expected Results

The install succeeds with exit code 0, the module is listed, the derived
package manifest names every export, and the prior module state is
restored. The test passes only when every per-step success criterion holds.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
