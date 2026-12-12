---
id: SR-027
title: "Code review — spec-objects-business PLAT-2201 accept vault metadata (PR 67)"
type: SpecReview
analysis: code-review
scope: "agent-ix/spec-objects-business PR 67 diff vs origin/main; typespec/main.tsp, the 13 record schemas, spec/functional/FR-010-record-key-owners.md, tests/test_record_key_owners.py; spec-objects-enterprise typespec/main.tsp and spec-objects-product-strategy PR 8 read for the same keys"
review_set: subset
---

## Summary

Reviewed PR 67 (PLAT-2201) with the code-review Python lane. Two high duplication findings:
the three metadata properties are written out 13 times in this TypeSpec, and the same
vocabulary is also declared by spec-objects-enterprise and spec-objects-product-strategy.

## Verdict

**FAIL** — both findings are duplication. They share one fix, a single home for the
vocabulary, and that home is a decision for the repository owner, so both are deferred and
the PR is not merged. The new test is behavioural: it validates a record carrying the three
keys against each schema and refuses an extra key. The module's pytest suite could not run
here, because the conftest reads `node_modules/@agent-ix/semantic-core` and installing the
project's npm dependencies was not approved for this session; CI stops in Set up Poetry.
Earlier, under PLAT-2201, the change was checked with the quire CLI: record-invalid errors on
vault notes are gone and an extra key is still refused.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | `audience`, `status` and `updated` (date) are written out in each of 13 object models rather than declared once and spread; a change to one key needs 13 edits. | typespec/main.tsp:163 |
| FND-002 | high | The same vocabulary is declared by spec-objects-enterprise on every model and by spec-objects-product-strategy PR 8 in `DOCUMENT_METADATA_PROPERTIES`; three repositories own one rule and no shared module or engine rule declares it. | typespec/main.tsp:163 |

## Dispositions

| FND | Outcome | Reason |
| --- | --- | --- |
| FND-001 | deferred | Fixed together with FND-002 once the owner chooses the home; a local model would still leave three repositories stating the keys, and the TypeSpec emitter could not be run here to regenerate the schemas. |
| FND-002 | deferred | Needs the owner's choice of one home: a shared semantic-core model, or quire skipping document metadata before schema validation. Not merged until then. |
