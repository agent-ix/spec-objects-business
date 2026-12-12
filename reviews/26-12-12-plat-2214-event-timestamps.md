---
id: SR-027
title: "Code review — PR #68 tagged Timestamp occurrence targets"
type: SpecReview
analysis: code-review
scope: "agent-ix/spec-objects-business PR #68 (PLAT-2214), git diff origin/main...peter/plat-2214-accept-timestamp-fields-on-business-events at 84c534f: typespec/main.tsp, spec_objects_business/schemas/OccurrenceTypeRef.json, spec/functional/FR-004-role-schemas.md, spec/tests.md, tests/test_event_occurrence.py, tests/fixtures/positive/event-timestamp-occurrence.md; read for context: tests/conftest.py, tests/test_role_schemas.py, tests/test_skeletons_and_validate.py, tests/test_manifest_semantic.py, spec_objects_business/skeletons/event.md, package.json"
review_set: subset
---
# SR-027: Code review — PR #68 tagged Timestamp occurrence targets

## Summary

PR #68 (PLAT-2214) widens the `OccurrenceTypeRef` marker that `Event.json`
requires so that a `Timestamp` field validates in both the bare-token form
and the tagged `{ kind: "KernelScalar", value: "Timestamp" }` form that the
Quire engine (quire 0.53.4, engine 0.63.5) extracts. It also adds
FR-004-AC-13, a positive event fixture, and TC-125/TC-126. The change does
what it says: with the branch installed, the fixture passes
`quire validate --okf --strict`, and a `Duration` row or a missing Timestamp
row still exits 3. But the module still pins semantic-core 0.3.3 while its
marker now encodes the 0.4.x tagged grammar. FR-004 is amended to except
itself from its own rule that such a grammar change "SHALL be handled by a
manifest version bump, not by widening a rule".

## Verdict

**FAIL**. There are two high findings. Under FND-001, the module now states
a second grammar form that belongs to a semantic-core release it does not
depend on, and its removal is phased behind a future pin move. Under FND-002,
the new tests re-implement setup that an existing fixture and helper already
provide.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-001 | high | `OccurrenceTypeRef.target` adds a locally written arm `{ kind: "KernelScalar"; value: KernelScalar.Timestamp }`. That arm is the `KernelScalar` arm of semantic-core 0.4.x `TypeRefTarget` (published 0.4.3 `TypeRefTarget.json`, `oneOf` arm 2), but `package.json` pins `@agent-ix/semantic-core` 0.3.3, whose `TypeRef.target` is the bare token (the hand-built bare-target records in `test_role_schemas.py` rely on that). So the module now carries a second statement of a grammar form owned by a release it does not depend on. FR-004 already says this exact situation (a semantic-core release that namespaces kernel scalars) "SHALL be handled by a manifest version bump, not by widening a rule". The PR adds a paragraph that grants itself the one exception "until the semantic-core pin moves to the tagged grammar and the bare form is retired". That is a phased removal behind a pin move, written as a justification for keeping the copy. The fix the FR itself prescribes is to move the pin to semantic-core 0.4.x (as spec-objects-enterprise does with `^0.4.4`), regenerate the schemas, keep only the tagged marker, and drop the exception paragraph. | typespec/main.tsp:53-58, spec_objects_business/schemas/OccurrenceTypeRef.json:6-29, spec/functional/FR-004-role-schemas.md:49-58, package.json:35 |
| FND-002 | high | Duplicated test setup. The new module fixture `occurrence_field` builds its own `referencing.Registry` and `Draft202012Validator` over the committed schemas, re-implementing the existing session fixture `schema_registry` (tests/conftest.py:262-294). The new `occurrence(target)` helper rebuilds the singular `FieldDecl` that `field(name, target)` in tests/test_role_schemas.py:33 already builds, and that sibling tests import (`test_variant_set_and_graph.py`, `test_fr208_meaning_refusals.py`). Searched: `grep -rn "Registry()\|def field\|\"lower\": 1, \"upper\": 1" tests/`. | tests/test_event_occurrence.py:29-52 |
| FND-003 | low | TC-126 reuses `semantic_target_value` to read a `KernelScalar` target, but that helper's docstring still says it returns "the URI from either the legacy string or typed SemanticId shape". The docstring no longer describes what it is used for. | tests/conftest.py:165-167, tests/test_event_occurrence.py:120-122 |

## Checks Run

Environment: `npm ci` fails with 401 on `@agent-ix/semantic-core`, and
`poetry install` fails on the private index. The checks ran against a
TypeSpec scratch install with a placeholder semantic-core (node_modules is a
gitignored symlink to the scratch install) and a venv with pytest,
jsonschema, ruff and black. The `quire` Python wheel is not installed, so
every engine-backed pytest row errors at setup (`quire_engine`), on
`origin/main` as well as on this branch.

| Check | origin/main | PR head 84c534f | After fixes |
|---|---|---|---|
| `ruff check .` | 0 | 0 | 0 |
| `black --check .` | 0 | 0 | 0 |
| `node scripts/generate-schemas.mjs --check` | 0 (27 match) | 0 (27 match) | 0 (27 match) |
| `pytest --continue-on-collection-errors` | 1: 15 failed, 204 passed, 22 errors | 1: 15 failed, 206 passed, 23 errors | 1: 15 failed, 206 passed, 23 errors |
| `quire matrix --strict --scope .` (quire 0.53.4) | 1: 13 design gaps | 1: 13 design gaps; FR-004-AC-13 `tagged` | 1: same |
| strict corpus, fixture installed via `quoin module install path:` | n/a | 0 | 0 |

The failures and errors on the branch are the same set as on `origin/main`:
the 15 `test_role_schemas` failures come from the placeholder semantic-core,
and the errors from the missing quire wheel. The one new error is TC-126,
which needs that wheel. TC-125 passes. Under the engine, the strict corpus
with the new fixture exits 0. Changing the row to `Duration`, or using
`negative/event-no-timestamp-row.md`, exits 3 with
`semantic.record-invalid ... at fields`, and the extracted target prints as
`{"kind":"KernelScalar","value":...}`. That confirms the engine emits the
tagged form.

## Test Standards and Mocks

The new tests are module-level functions, which is the repo-wide convention
(no `class Test*` anywhere in `tests/`). They carry a description,
Assumptions, Criteria and an `@pytest.mark.trace` marker binding
FR-004-AC-13. They use no mocks. TC-126 drives the real engine and
TC-125 the real committed schemas.

## Gap Analysis

Method: the mechanical steps of `quoin:gap-analysis`, scoped to this change
and folded into this review (the brief asks for one SpecReview per PR).
Plan completion: not assessed. `quire matrix --strict` reports FR-004-AC-13
as `tagged` by TC-125 and TC-126, and the change adds no untagged criterion.
The 13 `requirement-without-design` gaps exist identically on `origin/main`.
Measured against the PLAT-2214 ticket: the mismatch was located in this
module's event schema, and a timestamped fixture passes strict validation.
Both are done. Unavailable evidence: TC-126 has not run under pytest,
because the quire wheel is not installable here.

## Dispositions

Round 1, fix commit on this branch. Verdict after fixes: **FAIL**. FND-002 and
FND-003 are fixed, and FND-001 (high) stays open and blocks merge.

| FND | outcome | reason |
|---|---|---|
| FND-001 | deferred: blocked | The fix is the semantic-core 0.4.x pin move. That needs the `@agent-ix/semantic-core` 0.4.x TypeSpec package to regenerate all 27 schemas, and GitHub Packages returns 401 from this environment, so it cannot be done or verified here. A reviewer cannot grant an exception for the dual-form marker; that takes the repository owner's explicit approval with an expiry and a tracking ticket. Until one of the two happens, this finding blocks merge. |
| FND-002 | fixed | `occurrence_field` and `occurrence()` are removed. TC-125 now validates through `schema_registry("OccurrenceField")` and builds records with `field("occurred_at", target)` from `test_role_schemas`, whose `target` annotation now admits the tagged dict. TC-125 passes. |
| FND-003 | fixed | The `semantic_target_value` docstring now describes both tagged kinds (`SemanticId` URI and `KernelScalar` name). |
