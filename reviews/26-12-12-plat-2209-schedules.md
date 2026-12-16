---
id: SR-028
title: "Code review — PR #69 schedule object type and process timers"
type: SpecReview
analysis: code-review
scope: "agent-ix/spec-objects-business PR #69 (PLAT-2209), git diff peter/plat-2214-accept-timestamp-fields-on-business-events@84c534f...peter/plat-2209-add-a-schedule-type-and-process-timers-to@6b9d28e: typespec/main.tsp, spec_objects_business/manifest.yaml, spec_objects_business/schemas/ (Schedule, TimerDefinition, TimerKind, TimeBasis, IsoDuration, RecurrenceRule, TimeZoneName, ScheduleStatement, Process), spec_objects_business/skeletons/schedule.md, spec/functional/FR-014, FR-010, index.md, spec/spec.md, spec/tests.md, README.md, tests/test_schedule.py, tests/conftest.py, tests/test_construct_declarations.py, tests/test_record_key_owners.py, tests/test_relationships.py, tests/fixtures/positive/{schedule-elapsed-from-event,process-timers}.md, tests/fixtures/negative/{schedule-*,process-timer-unknown-kind}.md; read for context: spec/functional/FR-008, tests/test_model_tables.py, tests/test_skeletons_semantic.py, sibling module manifests in the installed catalog"
review_set: subset
---
# SR-028: Code review — PR #69 schedule object type and process timers

## Summary

PR #69 (PLAT-2209) is stacked on PR #68. It adds a `schedule` object type
with typed timing values, three relation verbs and two time-basis
invariants, an optional process `## Timers` table of BPMN timer
definitions, FR-014, a skeleton, two positive and five negative fixtures,
and TC-127 to TC-130. The design matches the ticket. With the branch
installed, the skeleton and the positive fixtures pass
`quire validate --okf --strict`. Each negative fixture exits 3 with
`semantic.record-invalid` at its own key (`relations`, `rrule`, `elapsed`,
`timers[1].kind`). The review found duplicated test machinery, an inlined
copy of the `IsoDuration` rule, a `timeCycle` pattern that does not type
its value, three new criteria that no test tags, and spec text that is out
of step with the tests.

## Verdict

**FAIL**. There are two high duplication findings: FND-001 (test
extraction and bundle machinery copied from existing tests) and FND-002
(the `IsoDuration` rule restated inside `TimerDefinition`). Medium and low
findings follow.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-001 | high | Duplicated test machinery. `extract_document` in `test_schedule.py` is the body of `extract_relations` (tests/test_relationships.py:116), the same `extract_semantic` payload key for key. Its own docstring says "as the relationships tests do". `schedule_bundle` rebuilds the bundle that imports `RoleSpec` `ROLE` from `agent-ix/spec-artifacts-process`, which `test_model_tables.py:211` already builds inline as `receiver_bundle`. That bundle now has two definitions to keep in step. Searched: `grep -rn "importedArtifacts\|def extract_relations\|extract_semantic(" tests/`. | tests/test_schedule.py:103-142, tests/test_model_tables.py:211-220, tests/test_relationships.py:116-130 |
| FND-002 | high | The `IsoDuration` rule is stated twice. `TimerDefinition`'s `timeDuration` branch inlines `pattern: isoDurationPattern, minLength: 2` instead of referring to the `IsoDuration` scalar it duplicates. The emitted `TimerDefinition.json` therefore carries a second copy of the regex and of the minimum length beside `IsoDuration.json`, and changing one leaves the other stale. | typespec/main.tsp:495-496, spec_objects_business/schemas/TimerDefinition.json:60 |
| FND-003 | medium | `quire matrix --strict` reports three new untagged criteria: FR-010-CON-2, FR-014-CON-1 and FR-014-CON-2 (each with Validation `Test`). On `origin/main` and on PR #68 the strict run reports 0 untagged. `spec/tests.md` maps FR-014-CON-1..3 to TC-128/TC-129, but no test carries those ids. | spec/functional/FR-014-schedule-and-process-timers.md:67-68, spec/functional/FR-010-record-key-owners.md:62, tests/test_schedule.py |
| FND-004 | medium | The `timeCycle` value is not typed. `^R[0-9]*/[^/]+(?:/[^/]+)?$` accepts any text after `R[n]/`. Measured: the timers fixture with `R/whenever` passes `quire validate --okf --strict` (exit 0), although FR-014 says `Value` SHALL be an ISO 8601 repeating interval. | typespec/main.tsp:499-500, spec_objects_business/schemas/TimerDefinition.json:80 |
| FND-005 | medium | TC-099 (`test_construct_declarations.py`, tracing FR-008-AC-1) now asserts that `schedule` declares no construct, but FR-008-AC-1 still reads "Variant set and graph declare no construct". The test asserts behavior its criterion does not state, and FR-008 is out of date. | tests/test_construct_declarations.py:19,32, spec/functional/FR-008-construct-declarations.md:85 |
| FND-006 | medium | FR-010's owner list is extended by a constraint, FR-010-CON-2 ("The owner list above SHALL also admit …"), instead of in the list itself, which is where FR-011 added `variants`. One rule now lives in two places of the FR, and FR-010-AC-1 ("in the owner list above") reads only one of them. | spec/functional/FR-010-record-key-owners.md:48,62 |
| FND-007 | medium | A `business-day-rule` schedule carries no timing value. `Schedule.json` requires nothing for it beyond the common keys (TC-128 admits one with only `time_basis`, `expected_output`, `on_delay` and the relations), and FR-014 gives no rule for it. Such a schedule says nothing checkable about when it is due, which is the ticket's stated problem. | typespec/main.tsp:403,437-462, spec/functional/FR-014-schedule-and-process-timers.md:35 |
| FND-008 | low | A timer's `step` is not checked against the process's `## Workflow` steps. The `TimerDefinition` doc calls it "a reader rule JSON Schema does not express", but no reader enforces it and FR-014 does not say who does, so a timer naming a missing step validates. | typespec/main.tsp:505, spec/functional/FR-014-schedule-and-process-timers.md |
| FND-009 | low | `edges()` guesses where an extraction keeps its relations (`record.get("relations") or record.get("record", {}).get("relations")`). The existing relationship tests read `record["relations"]` (`actual_relations`). A fallback that cannot be run here (no quire wheel) can hide a change in the shape it exists to check. | tests/test_schedule.py:145-148 |
| FND-010 | low | TC-090's skeleton sweep (FR-007-AC-2) now skips `schedule.md` because `relationship_bundle` imports no `RoleSpec`. TC-130 checks the schedule skeleton's (verb, target) pairs, but not the `relationSources` count, the `availability` state or the full row-for-row relation that TC-090 asserts for every other skeleton. | tests/test_relationships.py:199-205 |

## Duplication and Vendoring

Searched for a second home of each new item.

- No module in the installed catalog declares `schedules_process`,
  `owned_by_role` or `anchored_on`. The owner role resolves through the
  existing `agent-ix/spec-artifacts-process` `RoleSpec` import, with no
  local role type (FR-014-CON-3).
- No dependency (semantic-core 0.3.3/0.4.3, spec-artifacts-process)
  publishes an RRULE, IANA zone or ISO 8601 duration scalar. The kernel
  `Duration` scalar is unit-bearing (`Duration [ms]`, quoin FR-071-AC-4),
  not ISO 8601.
- `spec-objects-governance` carries its own private ISO 8601 duration
  pattern on `review_cadence`, and it already differs from this one (week
  mixing, the `,` fraction separator, positivity). Neither module depends
  on the other, and both encode an external standard rather than each
  other's artifact. That is not recorded as a finding here. A shared
  scalar in semantic-core would remove the divergence.

Inside the repo, FND-001 and FND-002 are the duplicates found.

## Checks Run

The environment is the same as SR-027's: a placeholder semantic-core,
no quire wheel, and an `npm ci` / `poetry install` that fail on private
registries.

| Check | PR #68 head 84c534f | PR #69 head 6b9d28e | After fixes |
|---|---|---|---|
| `ruff check .` | 0 | 0 | 0 |
| `black --check .` | 0 | 0 | 0 |
| `node scripts/generate-schemas.mjs --check` | 0 (27 match) | 0 (35 match) | 0 (35 match) |
| `pytest --continue-on-collection-errors` | 1: 15 failed, 206 passed, 23 errors | 1: 16 failed, 224 passed, 24 errors | 1: 16 failed, 224 passed, 24 errors (same set) |
| `quire matrix --strict --scope .` (quire 0.53.4) | 1: 0 untagged, 13 design gaps | 1: 3 untagged, 14 design gaps | 1: 0 untagged, 14 design gaps |
| strict corpus: skeleton + 2 positives | n/a | 0 each | 0 each |
| strict corpus: 5 negatives | n/a | 3 each, `semantic.record-invalid` at the fixture's own key | 3 each, same keys |

On pytest, the new failure is TC-129 and the new error is TC-130. TC-129
fails only because the placeholder semantic-core's `TypeRefTarget` refuses
bare targets, the same cause as the 15 pre-existing `test_role_schemas`
failures. With a placeholder that also admits a bare string, TC-127 to
TC-129 and all role-schema tests pass, and only 4 `test_schema_emission`
rows tied to the copied toolchain path fail. TC-130 needs the quire wheel.
On the matrix, the extra design gap is FR-014, which is
`requirement-without-design` like every other FR on `origin/main`.

## Test Standards and Mocks

The tests are module-level functions, which is the repo convention. Each
has a description, Assumptions, Criteria and an `@pytest.mark.trace`
marker. There are no mocks: TC-127 to TC-129 run against the shipped
manifest and schemas, and TC-130 against the real engine. The negative
fixtures go through the existing TC-054 sweep, which checks that each fails
with its own `expect` code and a detailed message.

## Gap Analysis

Method: the mechanical steps of `quoin:gap-analysis`, scoped to this change
and folded into this review. Plan completion: not assessed. Against the
PLAT-2209 ticket: the fields, links, the two invariants and the Timers
table are all present. The ticket's "business-day rule" basis exists in
name only (FND-007). Against the matrix: see FND-003. Unavailable evidence:
TC-130 and the TC-054 sweep over the new negatives have not run under
pytest (no quire wheel). The CLI strict corpus stands in for them.

## Dispositions

Round 1, fix commit on this branch, after merging PR #68's fix commits into
it. Verdict after fixes: **CONDITIONAL**. Both high findings and the four
fixable medium findings are fixed. FND-007 (medium), FND-008 and FND-010
(low) are deferred. PR #68's FND-001 (high) still applies to this branch,
because it carries that commit.

| FND | outcome | reason |
|---|---|---|
| FND-001 | fixed | A session fixture `role_import_bundle` in `tests/conftest.py` is now the one definition of the bundle that imports `RoleSpec` `ROLE`. TC-124's receiver test and TC-130 both use it, and the inline `receiver_bundle` is gone. TC-130 extracts through `extract_relations` from `test_relationships`, and `extract_document` and `schedule_bundle` are removed. Wiring checked with a stub `quire` (the wheel is unavailable): both tests reach `extract_semantic` with the RoleSpec import, and TC-130's payload has the same eight keys as before. |
| FND-002 | fixed | The `timeDuration` branch is now `$ref: "IsoDuration.json"`. `isoDurationBody` is the one TypeSpec statement of the duration grammar. It now requires at least one component, so `IsoDuration` drops `@minLength(2)`; `P`, `PT` and `P1DT` are still refused. `IsoDuration` and the `timeCycle` pattern both read it. The cycle's emitted regex embeds it because JSON Schema cannot `$ref` part of a pattern; that is generated from the one const and covered by the schema drift gate. |
| FND-003 | fixed | TC-128 now tags FR-014-CON-1 and TC-129 tags FR-014-CON-2, and FR-010-CON-2 is removed (see FND-006). `quire matrix --strict` reports 0 untagged criteria. Its remaining exit 1 comes from the `requirement-without-design` gaps that every FR has on `origin/main`. |
| FND-004 | fixed | The `timeCycle` value must be `R[n]/` followed by an ISO 8601 interval: start/end, start/duration, duration/end or a duration alone, built from `isoDateTimeBody` and `isoDurationBody` (`timeDate` reads `isoDateTimeBody` too). TC-129 admits all four interval forms and refuses `R/whenever`, `R/P` and a bare `P` duration. Under strict validation the timers fixture with `R/whenever` now exits 3 at `timers[2].value`, and `R/P1D/<date-time>` with a `P2D` duration exits 0. |
| FND-005 | fixed | FR-008-AC-1 now reads "Variant set, graph and schedule declare no construct." |
| FND-006 | fixed | The `process` `timers` key and the six `schedule` keys are now in FR-010's owner-list bullet, and FR-010-CON-2 is removed. |
| FND-007 | deferred: needs a product decision | How a business-day rule is written down (an RRULE with `BYDAY`/`BYSETPOS` plus a zone, a holiday calendar reference, or a new key) is a design choice that neither the PLAT-2209 ticket nor decision 9 makes. Choosing one in a review fix would invent the requirement. Needs a follow-up ticket. |
| FND-008 | deferred: engine rule | Checking that a timer names a step of its own process is a cross-key rule over `steps` and `timers` that JSON Schema cannot express. It needs a Quire engine reader rule, or an FR-014 statement of where that check lives. Neither belongs to this module's schema change. |
| FND-009 | fixed | `edges()` reads `record["relations"]`, the shape the existing relationship tests and `extract_relations` use, with no fallback. |
| FND-010 | deferred: unverifiable here | Bringing the schedule skeleton into TC-090 means adding the `RoleSpec` import to `relationship_bundle` and keeping qualified targets in `expected_relations`, which changes the bundle and expectations of every engine-backed relationships test. Those tests cannot run without the quire wheel, so the change would be unverified. TC-130 asserts the schedule skeleton's relation rows in order. |

## Merge with main (2026-12-16)

PR #68 was closed as superseded, because main already accepts the tagged
`KernelScalar` `Timestamp` target with its own tests. Merge b9a61e8 brings
main (0638c41) into this branch. It keeps main's `OccurrenceTypeRef`, FR-004
text and tests, and drops #68's event-occurrence test, fixture, review and its
FR-004-AC-13, TC-125 and TC-126 rows. TC-125 now means main's FR-010-AC-8
case again. The schedule and timer schemas regenerate against
semantic-core 0.4.5. PR #68's FND-001 no longer applies, because the bare
token is gone and the pin has moved.

Conflicts resolved: FR-010's owner list keeps main's preamble and adds the
`timers` and `schedule` keys; `tests/test_record_key_owners.py` takes main's
`state_machine` keys and adds `timers` to `process` and the `schedule` entry;
`tests/conftest.py` keeps `role_import_bundle` beside main's
`relation_provider_schemas`; `spec/tests.md` takes main's FR-013 row and keeps
the FR-014 row.

| Check | Result |
|---|---|
| `poe schemas-check` | 35 schemas match the committed output |
| `ruff check`, `black --check` | clean |
| pytest without the Quire wheel, skipping the three files that import it | 238 passed, 21 skipped, 1 xfailed |
| Not run here | `test_record_key_owners.py`, `test_model_tables.py`, `test_relationships.py` and 19 more tests import the Quire wheel from internal-pypi, which this environment can't reach. The three `test_indexed_aggregate_requires_its_fields_and_clauses` cases fail with `semantic.import-unresolved` and `UnknownRole` because the sibling modules are not installed here. |

The first CI run with the Quire wheel (publish off) failed five tests, all
from main moving relation-bearing types to the semantic-core 0.5.0 located
`RelationDecl`. Fixes on this branch:

| Commit | Fix |
|---|---|
| 7d6ccc7 | `Schedule.relations` takes the located relation items, its Relationships locator gains the optional `Source Multiplicity` column, and the test relations carry `name`, `sourceMultiplicity`, `multiplicity` and `sourceSpan`. |
| 4ecdce6 | TC-090's carrier list in `test_schema_emission.py` counts `Schedule.json`. |
| 97fdc6e, 558b460 | TC-130 calls `extract_semantic` directly, with the RoleSpec import bundle and every shipped schema as `schemaDocuments`, because main's `extract_relations` no longer takes a bundle and the engine resolves sibling `$ref`s only from supplied documents. |

CI on 558b460: schemas-check, ruff and black pass; pytest 307 passed,
7 skipped, 2 xfailed.

Verdict: **PASS**. FND-007, FND-008 and FND-010 stay deferred as above.
