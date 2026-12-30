import "@typespec/json-schema";
import "@agent-ix/semantic-core";

using TypeSpec.JsonSchema;
using AgentIx.Semantic.Core;

/**
 * Tier-2 business object declaration schemas (agent-ix/spec-objects-business#4).
 *
 * One model per business object type this module contributes, each validating
 * that type's Quire declaration record (fields, relations, clauses,
 * operations; quire-rs FR-070..FR-072) with type-specific required keys,
 * forbidden keys, and item rules (FR-004). Every grammar item is a `$ref` to
 * `@agent-ix/semantic-core` and is never redeclared here (FR-004-CON-1);
 * this namespace contributes archetype shapes only.
 * The manifest pins CoreRecord for every declaration. ObjectFrontmatter adds
 * the standalone business constraints (FR-009) to those shared fields.
 */
@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-objects-business/")
namespace AgentIx.SpecObjects.Business;

// The located-relationships mapping selects this carrier from Quire's schema provider.
const locatedRelationItems = #{
  `$ref`: "https://schemas.agent-ix.org/semantic-core/0.5.0/RelationDecl.json",
};

// ---------------------------------------------------------------------------
// Object artifact frontmatter (FR-009)
// ---------------------------------------------------------------------------

model ObjectFrontmatter {
  @pattern("^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$")
  id: string;
  @minLength(1) title: string;
  @minLength(1) type: string;
  object?: string;
  ...Record<unknown>;
}

/** Opt-in bindings for a machine that consumes authority-bearing events. */
model StateMachineFrontmatter extends ObjectFrontmatter {
  operating_contract?: MachineOperatingContract;
}

/** A machine-local reference with an optional namespace prefix. */
@pattern("^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$")
scalar MachineRowId extends string;

/** The role or authority bound to one machine-local actor name. */
model MachineActorBinding {
  id: Identifier;
  authority: SemanticId;
  ...Record<never>;
}

/** A declared unconditional move or a move governed by a named clause. */
enum MachineGuardMode {
  unconditional,
  clause,
}

/**
 * Bind one existing transition operation to its event and authority. The
 * operation resolves to exactly one row of the owning state_machine. The row
 * retains its source, target and guard. This binding supplies the admitted
 * event, actor, effect permissions and outgoing events for the same row.
 */
model MachineTransitionBinding {
  id: MachineRowId;
  operation: Identifier;
  event: SemanticId;
  actor: Identifier;
  guard_mode: MachineGuardMode;
  @extension("uniqueItems", true) permitted_effects: SemanticId[];
  @extension("uniqueItems", true) emitted_events: SemanticId[];
  ...Record<never>;
}

/** Issuer and freshness rule for a fact used by a guard clause. */
model MachineGuardEvidence {
  fact: SemanticId;
  authority: SemanticId;
  freshness_rule?: SemanticId;
  ...Record<never>;
}

/** Allowed responses to missing guard evidence. None authorizes a move. */
enum MachineUnknownDisposition {
  refuse,
  waitForEvidence: "wait-for-evidence",
  reconcile,
}

/** A named clause in the owning machine and the evidence needed to read it. */
model MachineGuardBinding {
  clause: Identifier;
  @minItems(1) evidence: MachineGuardEvidence[];
  on_unknown: MachineUnknownDisposition;
  ...Record<never>;
}

/** Owner, start, expiry and cancellation references for a declared clock. */
model MachineClockBinding {
  id: Identifier;
  authority: SemanticId;
  starts_on: SemanticId;
  expires_as: SemanticId;
  /** Owning rule that defines the duration, source, domain, scope and replacement. */
  duration_rule: SemanticId;
  @extension("uniqueItems", true) cancel_on: SemanticId[];
  ...Record<never>;
}

/**
 * Supplemental bindings for the existing state and transition tables. The
 * state names resolve locally. Each transition operation and guard clause is
 * referenced exactly once. A corpus reader checks these joins and the machine's
 * declared consumes/raises edges. JSON Schema checks the shape of the bindings.
 */
model MachineOperatingContract {
  owner: SemanticId;
  subject: SemanticId;
  common_contract: SemanticId;
  @minLength(1) common_revision: string;
  initial_state: Identifier;
  @extension("uniqueItems", true) terminal_states: Identifier[];
  @minItems(1) actors: MachineActorBinding[];
  @minItems(1) transitions: MachineTransitionBinding[];
  guards: MachineGuardBinding[];
  clocks: MachineClockBinding[];
  ...Record<never>;
}

/** How much depends on a process. The values are those of a governed asset. */
enum ProcessCriticality {
  low,
  medium,
  high,
  critical,
}

/** The frontmatter of a process: that of an object, and its criticality (FR-024). */
model ProcessFrontmatter {
  ...ObjectFrontmatter;
  criticality?: ProcessCriticality;
}

// ---------------------------------------------------------------------------
// Support models
// ---------------------------------------------------------------------------

/**
 * Open marker: a `FieldDecl` flagged as identity. Used only as the `@contains`
 * predicate for the "≥ 1 identity field" and "0 identity fields" item rules;
 * it is deliberately open so it matches any identity-flagged field.
 */
model IdentityField {
  identity: true;
}

/** Open marker: a `TypeRef` whose target is the kernel `Timestamp` scalar. */
model OccurrenceTypeRef {
  target: {
    kind: "KernelScalar";
    value: KernelScalar.Timestamp;
  };
}

/**
 * Open marker: a `FieldDecl` whose type targets `Timestamp` — the occurrence
 * time an event declaration must carry. Used as a `@contains` predicate.
 */
model OccurrenceField {
  type: OccurrenceTypeRef;
}

/** One entry of a domain's ubiquitous language. */
model Term {
  @minLength(1) term: string;
  doc: string;
}

/**
 * One state-machine transition.
 *
 * Reader rules JSON Schema cannot express (FR-004): `from` and `to` name a
 * `states[].value` of the same record, and `trigger` names an
 * `operations[].name` of the same record. Neither is claimed as a schema
 * refusal; both are stated for the extractor that first populates `states`
 * and `transitions`.
 */
@extension("not", #{ required: #["guard", "guardExpression"] })
model Transition {
  from: Identifier;
  to: Identifier;
  trigger: Identifier;
  guard?: ClauseRef;
  guardExpression?: Expression;
  emits?: SemanticId;
  ...Record<never>;
}

/**
 * An inline Quire expression carried opaquely: the authored text and the span
 * of that text. A `Guard` cell or a `Pre:`/`Post:` line holding an expression
 * rather than a clause id is carried this way (quire-rs FR-071, FR-075).
 */
model Expression {
  kind: "expression";
  @minLength(1) text: string;
  sourceSpan: SourceLocus;
  ...Record<never>;
}

/** Which contract line of an operation an expression was authored on. */
enum ExpressionSlot {
  pre,
  post,
}

/**
 * The inline expression of one operation `Pre:` or `Post:` line. It sits
 * beside `operations` because `OperationDecl.pre` and `post` carry clause
 * references only. `operation` names an `operations[].name` of the same
 * record, a reader rule JSON Schema does not express.
 */
model OperationExpression {
  operation: Identifier;
  slot: ExpressionSlot;
  expression: Expression;
  ...Record<never>;
}

/** One member of a population: a declared type. */
model PopulationMember {
  type: AgentIx.Semantic.Core.TypeRef;
  ...Record<never>;
}

/** Whether a population's membership is fixed (`closed`) or may grow (`open`). */
enum PopulationExtent {
  closed,
  open,
}

/** Closed set of process step kinds. */
enum StepKind {
  command,
  event,
  decision,
  compensation,
  wait,
}

/** One step of a business process. */
model ProcessStep {
  name: Identifier;
  kind: StepKind;
  consumes?: SemanticId[];
  emits?: SemanticId[];
  /** The role responsible for accepting a handoff from this step. */
  receiver?: SemanticId;
  /** The system, data pipeline or connection the step relies on (FR-020). */
  uses?: SemanticId;
  doc?: string;
  ...Record<never>;
}

/**
 * One row of a process `## Compensations` table: a compensation step and the
 * step it takes back. Both name a step of the same process, a reader rule JSON
 * Schema does not express.
 */
model Compensation {
  step: Identifier;
  undoes: Identifier;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Object-type declaration records
// ---------------------------------------------------------------------------

/**
 * A bounded context. A domain declares a boundary, not data: `fields`,
 * `operations` and `clauses` are forbidden by the seal (QSpec FR-208: a
 * namespace declares no fields and no operations, and a `quire` clause on it
 * is `unsupported_construct`/`declaration-form`).
 */
model Domain {
  @extension("items", locatedRelationItems)
  relations?: RelationDecl[];
  vocabulary?: Term[];
  ...Record<never>;
}

/**
 * An entity: identified data with its own lifecycle. At most one role answers
 * for it (FR-018).
 */
@extension("allOf", #[
  #{
    properties: #{
      relations: #{
        contains: accountableToEdge,
        minContains: 0,
        maxContains: 1,
      },
    },
  },
])
model Entity {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  @extension("items", locatedRelationItems)
  relations?: RelationDecl[];
  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  operationExpressions?: OperationExpression[];
  ...Record<never>;
}

/**
 * An entity whose identity is local to its owner. `relations` is forbidden by
 * the seal: a nested entity is reached through its owner. It carries no
 * `owner` key: the owner is the single inbound composite edge a bundle
 * declares for the artifact (a bundle rule, quoin FR-123), so no per-artifact
 * extraction can fill it. Identity locality is prose the schema does not
 * express.
 */
model NestedEntity {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  operationExpressions?: OperationExpression[];
  ...Record<never>;
}

/**
 * A value object: equality by value, so it carries no identity field of its
 * own. `relations` and `operations` are forbidden by the seal (QSpec FR-208:
 * an operation of a record value type is `unsupported_construct`/
 * `declaration-form`).
 */
model ValueObject {
  @minItems(1)
  @contains(IdentityField)
  @minContains(0)
  @maxContains(0)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  ...Record<never>;
}

/** An aggregate root: the consistency boundary that exists to enforce invariants. */
model AggregateRoot {
  @contains(IdentityField)
  fields: FieldDecl[];

  @minItems(1)
  clauses: ClauseRef[];

  @extension("items", locatedRelationItems)
  relations?: RelationDecl[];
  operations?: OperationDecl[];
  operationExpressions?: OperationExpression[];
  @extension("items", locatedRelationItems)
  @extension("readOnly", true)
  members?: RelationDecl[];
  emits?: SemanticId[];
  ...Record<never>;
}

/**
 * A repository: persistence operations over an aggregate. `fields` and
 * `clauses` are forbidden by the seal, and each operation's `pre`/`post` (a
 * `Pre:`/`Post:` contract) must be empty or absent (QSpec FR-208: an
 * operation contract or a `quire` clause on a persistence interface is
 * `unsupported_construct`/`declaration-form`).
 */
@extension(
  "allOf",
  #[
    #{
      properties: #{
        operations: #{
          not: #{
            contains: #{
              anyOf: #[
                #{ required: #["pre"], properties: #{ pre: #{ minItems: 1 } } },
                #{ required: #["post"], properties: #{ post: #{ minItems: 1 } } }
              ]
            }
          }
        }
      }
    }
  ]
)
model Repository {
  @minItems(1)
  operations: OperationDecl[];

  persists?: SemanticId[];
  ...Record<never>;
}

/**
 * A domain event declaration.
 *
 * The declared shape carries no identity field and no `eventId`: occurrence
 * identity belongs to the runtime record, not the declaration. It must carry at
 * least one occurrence field (a `Timestamp`), expressed as a second `contains`
 * predicate through `allOf`, because JSON Schema admits one `contains` per
 * array. `operations` is forbidden by the seal.
 */
@extension(
  "allOf",
  #[#{ properties: #{ fields: #{ contains: #{ `$ref`: "OccurrenceField.json" } } } }]
)
model Event {
  @minItems(1)
  @contains(IdentityField)
  @minContains(0)
  @maxContains(0)
  fields: FieldDecl[];

  clauses?: ClauseRef[];
  source?: SemanticId;
  ...Record<never>;
}

/** A state machine: one operation per transition command. */
model StateMachine {
  @minItems(1)
  operations: OperationDecl[];

  operationExpressions?: OperationExpression[];
  fields?: FieldDecl[];
  /** The unchanged operating bindings extracted from the optional frontmatter. */
  operating_contract?: MachineOperatingContract;
  /** The property holding the current state, named in the State Field section. */
  stateField?: Identifier;
  states?: EnumValue[];
  transitions?: Transition[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * A business process. Its `fields` carry the correlation key, so at least one
 * is an identity field. Its `relations` carry at most one `accountable_to`
 * edge (to a `RoleSpec`), so a process has one owner (FR-015). A process with
 * `compensations` has a step of kind `compensation` (FR-021).
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ relations: #{ contains: accountableToEdge, minContains: 0, maxContains: 1 } } },
    #{
      `if`: #{ properties: #{ compensations: #{ minItems: 1 } }, required: #["compensations"] },
      `then`: #{
        properties: #{
          steps: #{ contains: #{ properties: #{ kind: #{ `const`: "compensation" } }, required: #["kind"] } }
        }
      }
    }
  ]
)
model Process {
  @minItems(1)
  @contains(IdentityField)
  fields: FieldDecl[];

  steps?: ProcessStep[];
  /** BPMN timer definitions, one per `## Timers` row (PLAT-2209). */
  timers?: TimerDefinition[];
  /** Which step each compensation step takes back (FR-021). */
  compensations?: Compensation[];
  states?: EnumValue[];
  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  operationExpressions?: OperationExpression[];
  emits?: SemanticId[];

  /** Read from the frontmatter (FR-024). */
  criticality?: ProcessCriticality;

  @extension("items", locatedRelationItems)
  relations?: RelationDecl[];
  ...Record<never>;
}

/**
 * A population: the declared types whose instances a model ranges over, with
 * one `extent` for the whole population. A population declares membership,
 * not data: `fields` and `operations` are forbidden by the seal.
 */
model Population {
  extent?: PopulationExtent;
  members?: PopulationMember[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/** A controlled label vocabulary. `fields` and `operations` are forbidden by the seal. */
model Enumeration {
  values?: EnumValue[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * One variant of a closed union, one row of the `## Variants` table. `payload`
 * is the artifact id of the type the selected variant carries (a table cell
 * reads a `SemanticId`, not a `TypeRef` object); a variant with no payload
 * leaves the cell empty and omits the key.
 */
model VariantDecl {
  name: Identifier;
  payload?: SemanticId;
  description?: string;
  ...Record<never>;
}

/**
 * A closed discriminated union: a closed set of variants, each carrying the
 * payload its selection requires. The `## Variants` table is read by the
 * module's body extraction; the declaration record carries no fields or
 * operations, which the seal forbids.
 */
model VariantSet {
  variants?: VariantDecl[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * An acyclic partial order: nodes, edges, and the concurrent branches the
 * edges leave unordered. It has no current state, so it declares no `states`,
 * `transitions`, `fields` or `operations`; the seal forbids them. The
 * graph itself is the required `## Graph` mermaid block, which the module's
 * body extraction reads.
 */
model Graph {
  clauses?: ClauseRef[];
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Schedules and process timers (PLAT-2209)
// ---------------------------------------------------------------------------

/**
 * The body of an ISO 8601 duration such as `PT4H` or `P1DT12H`: at least one
 * component, and no empty time part. `IsoDuration`, the `timeDuration` timer
 * value and the `timeCycle` interval all read it from here.
 */
const isoDurationBody = "P(?:(?:[0-9]+Y(?:[0-9]+M)?(?:[0-9]+W)?(?:[0-9]+D)?|[0-9]+M(?:[0-9]+W)?(?:[0-9]+D)?|[0-9]+W(?:[0-9]+D)?|[0-9]+D)(?:T(?:[0-9]+H(?:[0-9]+M)?(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+M(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+(?:[.,][0-9]+)?S))?|T(?:[0-9]+H(?:[0-9]+M)?(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+M(?:[0-9]+(?:[.,][0-9]+)?S)?|[0-9]+(?:[.,][0-9]+)?S))";

/**
 * The body of an ISO 8601 date-time such as `2026-01-05T09:00:00Z`, read by
 * the `timeDate` timer value and the `timeCycle` interval.
 */
const isoDateTimeBody = "[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}(?::[0-9]{2}(?:[.][0-9]+)?)?(?:Z|[+-][0-9]{2}:[0-9]{2})?";

/** A relation of a schedule's `relations`, matched by its verb. */
const schedulesProcessEdge = #{ properties: #{ verb: #{ `const`: "schedules_process" } }, required: #["verb"] };
const ownedByRoleEdge = #{ properties: #{ verb: #{ `const`: "owned_by_role" } }, required: #["verb"] };
const anchoredOnEdge = #{ properties: #{ verb: #{ `const`: "anchored_on" } }, required: #["verb"] };
const accountableToEdge = #{ properties: #{ verb: #{ `const`: "accountable_to" } }, required: #["verb"] };

/** What a schedule's timing is measured from. */
enum TimeBasis {
  localRecurrence: "local-recurrence",
  elapsedFromEvent: "elapsed-from-event",
  businessDayRule: "business-day-rule",
}

/**
 * An RFC 5545 RRULE value: the `FREQ` rule part first, then `;NAME=value`
 * rule parts, with an optional `RRULE:` prefix.
 */
@pattern("^(?:RRULE:)?FREQ=(?:SECONDLY|MINUTELY|HOURLY|DAILY|WEEKLY|MONTHLY|YEARLY)(?:;[A-Z]+=[A-Za-z0-9,+-]+)*$")
scalar RecurrenceRule extends string;

/**
 * An IANA time zone name such as `Europe/Paris` or `UTC`. The pattern checks
 * the name's form; whether the tz database lists it is a reader rule.
 */
@pattern("^[A-Za-z][A-Za-z0-9_+-]*(?:/[A-Za-z0-9_+-]+)*$")
scalar TimeZoneName extends string;

/** An ISO 8601 duration; `P` alone is not one. */
@pattern("^${isoDurationBody}$")
scalar IsoDuration extends string;

/** A non-empty statement a schedule makes for the people who run it. */
@minLength(1)
scalar ScheduleStatement extends string;

/**
 * Timing intent for a process: when a run is expected, what it is expected to
 * produce, and what to do when it runs late. Whether a run happened stays in
 * the tool that ran it, so the record carries no run history.
 *
 * Its `relations` carry exactly one `schedules_process` edge (to a process),
 * exactly one `owned_by_role` edge (to a `RoleSpec`) and at most one
 * `anchored_on` edge (to an event). A `local-recurrence` schedule requires
 * `rrule` and `time_zone`; an `elapsed-from-event` schedule requires an
 * `anchored_on` edge and an `elapsed` duration greater than zero.
 */
@extension(
  "allOf",
  #[
    #{ properties: #{ relations: #{ contains: schedulesProcessEdge, minContains: 1, maxContains: 1 } } },
    #{ properties: #{ relations: #{ contains: ownedByRoleEdge, minContains: 1, maxContains: 1 } } },
    #{ properties: #{ relations: #{ contains: anchoredOnEdge, minContains: 0, maxContains: 1 } } },
    #{
      `if`: #{ properties: #{ time_basis: #{ `const`: "local-recurrence" } }, required: #["time_basis"] },
      `then`: #{ required: #["rrule", "time_zone"] }
    },
    #{
      `if`: #{ properties: #{ time_basis: #{ `const`: "elapsed-from-event" } }, required: #["time_basis"] },
      `then`: #{
        required: #["elapsed", "relations"],
        properties: #{
          elapsed: #{ pattern: "[1-9]" },
          relations: #{ contains: anchoredOnEdge, minContains: 1 }
        }
      }
    }
  ]
)
model Schedule {
  time_basis: TimeBasis;
  rrule?: RecurrenceRule;
  time_zone?: TimeZoneName;
  elapsed?: IsoDuration;
  expected_output: ScheduleStatement;
  on_delay: ScheduleStatement;

  @extension("items", locatedRelationItems)
  relations: RelationDecl[];
  ...Record<never>;
}

/** The BPMN timer event definition kinds. */
enum TimerKind {
  timeDate,
  timeDuration,
  timeCycle,
}

/**
 * One row of a process `## Timers` table: the step the timer belongs to, its
 * BPMN definition kind, and its ISO 8601 value. A `timeDate` is a date-time, a
 * `timeDuration` a duration, and a `timeCycle` a repeating interval
 * `R[n]/<interval>`, whose interval is start/end, start/duration,
 * duration/end or a duration alone. `step` names a step of the same process,
 * a reader rule JSON Schema does not express.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ kind: #{ `const`: "timeDate" } }, required: #["kind"] },
      `then`: #{ properties: #{ value: #{ pattern: "^${isoDateTimeBody}$" } } }
    },
    #{
      `if`: #{ properties: #{ kind: #{ `const`: "timeDuration" } }, required: #["kind"] },
      `then`: #{ properties: #{ value: #{ `$ref`: "IsoDuration.json" } } }
    },
    #{
      `if`: #{ properties: #{ kind: #{ `const`: "timeCycle" } }, required: #["kind"] },
      `then`: #{
        properties: #{
          value: #{
            pattern: "^R[0-9]*/(?:${isoDateTimeBody}/(?:${isoDateTimeBody}|${isoDurationBody})|${isoDurationBody}(?:/${isoDateTimeBody})?)$"
          }
        }
      }
    }
  ]
)
model TimerDefinition {
  step: Identifier;
  kind: TimerKind;
  @minLength(1) value: string;
  ...Record<never>;
}
