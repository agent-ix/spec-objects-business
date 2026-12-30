---
id: FR-023
title: Bind a state machine to its actors, events and evidence
type: FR
relationships:
  - target: ix://agent-ix/spec-objects-business/US-001
    type: implements
  - target: ix://agent-ix/spec-objects-business/FR-006
    type: depends_on
  - target: ix://agent-ix/spec-objects-business/FR-007
    type: depends_on
---
# FR-023: Bind a state machine to its actors, events and evidence

## Description

A state machine can declare the operating context for its existing state, event, transition and guard definitions. Where a machine opts in using `operating_contract`, the module SHALL validate its frontmatter against `MachineOperatingContract` through `StateMachineFrontmatter`.

The existing `state_machine` artifact remains authoritative for state names, transition endpoints, operations and guard expressions. An `event` remains the declaration of a single event payload and may link to one reusable envelope using `uses_envelope`. For a linked envelope the event's existing occurrence field projects the envelope's occurrence. An author declares no second wire value for the same occurrence. An event that allows an explicitly unknown envelope occurrence declares an optional occurrence projection. The owning reader rejects competing envelope links or divergent occurrence values.

## Behavior

| Declaration | Meaning |
|---|---|
| `MachineOperatingContract` | The owner, exact subject, shared contract and immutable revision, initial and terminal states, actors, transitions, guards and clocks |
| `MachineActorBinding` | Machine-local actor name and its authority reference |
| `MachineTransitionBinding` | Stable row ID, one existing operation, event, actor, explicit guard mode, permitted effects and emitted events |
| `MachineGuardBinding` and `MachineGuardEvidence` | An existing guard clause, its required facts and authorities, optional freshness rules, and the disposition on unknown evidence |
| `MachineClockBinding` | Clock ID, authority, start event, expiry event, duration-rule reference and cancellation events |
| `consumes`, `raises` | The machine's closed incoming and outgoing event inventories, respectively |
| `uses_envelope` | An event's relationship to its shared `value_object` envelope |

An author declares a separate operation for each opted-in transition row. The `operation` reference names that row's existing `Trigger` cell. The `event` reference names its triggering event in the consumed inventory. To express alternatives across events or actors, use a row and operation for each alternative. Source and target reference named states. Creation either enters the declared initial state at a documented creation boundary or starts from a declared source state.

The row's `From`, `To` and `Guard` remain in the existing transition table. `guard_mode: clause` requires a `Guard` cell that names an existing clause with a `MachineGuardBinding`. Compound conditions use one named clause with the combined evidence requirements. `guard_mode: unconditional` requires an empty `Guard` cell and explicitly declares the unconditional form. An inline expression has no clause key to bind. The frontmatter `emitted_events` names all outgoing events for each opted-in transition, so its `Emits` cell stays empty. This keeps one authoritative definition of each aspect of the transition.

An author names one initial state and all terminal states from the existing state table. A continuous machine can declare an empty terminal-state array. Each guard binding names an existing clause, lists the authority for each required fact and chooses `refuse`, `wait-for-evidence` or `reconcile` for unknown evidence. These values describe the local response to missing evidence. They confer no authority to take the guarded transition. A clock expiry names an event and its authority. The referenced duration rule defines the duration and unit, clock source and domain, scope and replacement conditions in the owning specification. The binding adds the start, expiry and cancellation event references for the modeled machine.

The frontmatter schemas validate shape, required keys, primitive and reference syntax, and the supported unknown-evidence dispositions. `quire extract --semantic` exposes the checked `operating_contract` in `.semantic.record` and the existing state and transition declarations in `.semantic.model`. Quire's existing model and corpus checks resolve state endpoints, trigger operations, guard clause references and typed event and envelope edges. A machine reader joins the supplemental bindings to the existing declarations and verifies unique operation-to-row and guard-clause bindings, declared actor names, known initial and terminal states, inventory membership, reachability and cross-repository event completeness. It compares resolved corpus identities using each reference's source repository context. A bare local edge target and its fully qualified form can name the same event.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-023-AC-1 | The existing state and event artifacts validate without opting into the new machine bindings or the envelope relationship. | Test |
| FR-023-AC-2 | The module accepts a generic operating machine with the declared roles, state markers, existing transitions and guard clauses, typed event inventory and an event with a reusable envelope. Semantic extraction exposes both the operating bindings and the existing model. | Test |
| FR-023-AC-3 | Strict validation rejects a missing table state or operation, a dangling guard, a declared event or envelope edge with an absent or incorrectly typed target, and wrongly shaped operating metadata. | Test |
| FR-023-AC-4 | The module's published authoring instructions identify the existing types and binding schema names, the single source of each declaration and the limit of structural, reference and reader checks. | Inspection |

## Formal example

The [shipment release model](../formal/shipment-release.fsl) matches the generic machine fixture. It exercises 48 state, event and evidence combinations, 32 state and timer-authority combinations, and traces that reach all four states. It checks that a release requires the matching approval and true evidence, a qualified clock event authorizes expiry only, and terminal duplicates repeat no effect. Run `fsl run shipment-release.run.json` from `spec/formal/`. The request must return `true`. This model was checked with FSL 0.4.1.

## Dependencies

[FR-006](./FR-006-model-table-locators.md) declares the state and transition tables. [FR-007](./FR-007-relationships-table.md) declares the machine and event relationship format. The owning repository's common operating contract defines how a consumer selects and executes a transition.
