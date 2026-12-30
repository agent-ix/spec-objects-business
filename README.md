# spec-objects-business

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: tier-2 business ObjectTypes (DDD: domain, entity, value_object, aggregate_root, repository, event, state_machine, process, enumeration)

Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin).

## Document metadata

Use a Quire engine or CLI that supports the manifest's `core_record`
key. Earlier engines reject this manifest. Quire applies
`@agent-ix/quire-record` 1.0.0 and the enterprise classification profile
2.0.0 from `agent-ix/spec-objects-enterprise` to every object type. The
standalone JSON schemas describe closed declaration payloads. Quire combines
them with the shared fields when validating documents.

The [enumeration template](spec_objects_business/templates/enumeration.md)
shows three optional frontmatter fields.

```yaml
classification: internal
status: draft
updated: "2026-12-01"
```

Rename frontmatter `audience` to `classification` and choose `public`,
`internal`, `confidential` or `restricted`. Quire rejects the old key and leaves the file unchanged.
Use a string for `status` and a quoted calendar date for `updated`.
Standalone documents still require a letter-led `id`, nonempty `type` and
nonempty `title`. IDs may contain single hyphens between segments.

A field can name the classes of the data it holds: add a `Carries` column to
`## Properties` with `data_classification` ids of `spec-objects-security`. This
column needs Quire CLI 0.62.1 or later; the rest of the module does not.
Without the security module, Quire warns that no loaded module declares
`data_classification`, and strict validation reports a document of that type as
unknown. It accepts the cells that name one.

Use a Quire CLI with quire-rs FR-110 and FR-111 to load this module; an earlier
one refuses the manifest. The tests use Quire CLI 0.62.1, pinned in
`tools/package.json`.

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-objects-business`.
The package root **is** the Filament module (`manifest.yaml` + schemas/templates),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-objects-business
```

## Generated native declaration assets

The manual native release workflow defaults to `promote-draft`. From the
matching `vX.Y.Z` tag, provide the reviewed SHA-256 of the staged
`native-release.json`; the workflow builds a metadata-only inspector from a
separately pinned FCD revision, checks the typed asset inventory, and promotes
the draft only after inspection succeeds. It does not run platform-bound
packages on its Linux runner. The explicit `build-only` operation retains the
Linux reusable build for releases whose codec pin matches that runner. The
current Darwin arm64 / CPython 3.13 bundle is built and runtime-verified on its
target host. All three language packages and the matching codec wheel are
distributed as versioned GitHub Release assets, not published to npm,
crates.io or PyPI.

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-objects-business

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-objects-business
```

## Object types provided

| Object | `type:` | Description |
|--------|---------|-------------|
| Domain | `domain` | A bounded context defining what it owns vs. delegates to neighbouring contexts, with an optional entity summary, ERD, and ubiquitous language. It owns the records of a type that another module declares when it contains a `population` that lists the type. |
| Entity | `entity` | An object with a stable identity field plus its typed attributes and their meaning. |
| Value object | `value_object` | An immutable value defined by its components, with equality and validity rules but no identity of its own. |
| Aggregate root | `aggregate_root` | The consistency boundary — root, nested entities, owned value objects, and the invariants the root enforces over them. |
| Nested entity | `nested_entity` | An entity owned by an aggregate root, with parent-local identity whose every mutation is mediated by the parent. |
| Repository | `repository` | The collection-like access point that loads and saves whole aggregates, with each operation's signature, behaviour, and failure semantics. |
| Event | `event` | A domain/integration event whose payload contract is given as a JSON Schema. |
| State machine | `state_machine` | An object lifecycle declared through the States and Transitions tables, with an optional State Field binding. |
| Process | `process` | A workflow/saga with optional state diagrams, specification, and algorithm. With Quire engine 0.63.2 or later, a process step may include an optional `Receiver` SemanticId naming the receiving `RoleSpec` in a `Steps` table. A process names each `governed_asset`, `data_pipeline` or `system_connection` it relies on with a `uses` row, and a step names one in the optional `Uses` column of a `Steps` table. An optional `## Compensations` table (`Step \| Undoes`) says which step each compensation step takes back. |
| Enumeration | `enumeration` | A controlled label vocabulary (state names, kinds, codes) as a `Value | Description` table referenced by exact string. |
| Schedule | `schedule` | The timing intent of one process: a time basis (`local-recurrence`, `elapsed-from-event` or `business-day-rule`), an RFC 5545 rule, IANA time zone or ISO 8601 duration, the expected output, and what happens on delay, with one owning `RoleSpec`. A `process` may add an optional `## Timers` table (`Step \| Kind \| Value`) of BPMN `timeDate`, `timeDuration` or `timeCycle` timers. |

### State machine binding

To bind a state machine to the property that holds its current state, add a
`## State Field` section. Put one property name on its own line in backticks.
Name a field the machine declares in `## Properties` or an effective inherited
field. For the OrderLifecycle template, use `` `current_state` ``. Omit the
section for an unbound machine.

### State machine operating contract

Use `state_machine` for the states, transition operations and named guard
clauses. Add `operating_contract` to its frontmatter when the machine also
records actors, event and effect bindings, evidence ownership and clocks.
It uses `StateMachineFrontmatter` and `MachineOperatingContract`. The nested
types are `MachineActorBinding`, `MachineTransitionBinding`,
`MachineGuardBinding`, `MachineGuardEvidence` and `MachineClockBinding`.

Name the initial and terminal states from the existing `States` table. A
continuous machine can use an empty `terminal_states` list. Declare incoming
and outgoing event inventories by `consumes` and `raises` edges to `event`
artifacts. An `event` may use one `uses_envelope` edge to its shared
`value_object` envelope. Its existing occurrence field projects that envelope's
occurrence. The owning reader checks that the same wire value is used in both
views. The event's own payload stays in its existing declaration.

For each event and actor alternative, declare one row and one operation in
`Operations`. The binding's `operation` names the `Trigger` cell. Keep `From`,
`To` and `Guard` in the existing transition table. Both endpoints name declared
states. Enter the initial state at the documented creation boundary. Select
`guard_mode: clause` with a named clause in the `Guard` cell, or choose
`guard_mode: unconditional` and leave that cell empty. A named clause may
combine conditions. Name its evidence and authorities in a
`MachineGuardBinding`. The `on_unknown` disposition describes how the caller
records or resolves missing evidence. It cannot authorize a transition. Leave
`Emits` empty and declare all outgoing events for that row in `emitted_events`.

The [operating bindings requirement](spec/functional/FR-023-state-machine-operating-bindings.md)
describes the validation boundary. Quire checks the frontmatter schema,
existing transition references and typed relationship edges. `quire extract
--semantic` returns the checked bindings in `.semantic.record.operating_contract`
and the existing state and transition declarations in `.semantic.model`. An
operating machine reader checks cross-section joins such as the initial state,
actor names and whether each binding's events occur in the machine's
inventories. It resolves local edge names and fully qualified binding references
against the loaded corpus before comparing them. Its clock duration rule
specifies the clock source and domain, scope, duration and unit, and when the
clock may be replaced.

| Design content | Where to declare it |
|---|---|
| Machine ID, subject, owner, initial and terminal states | Artifact `id` and `operating_contract` references. State names remain in `States` |
| Diagrams and responsibility boundary | Machine narrative, outside the typed state and transition table sections |
| Transition rows and event payloads | Existing `Transitions` and `Operations`, `MachineTransitionBinding`, and the linked `event` artifacts |
| Guards, evidence and expiry | Named clauses, `MachineGuardBinding`, and `MachineClockBinding`. The owning contract defines how to evaluate evidence and expiry |
| Invariants, failure paths and conformance | Owning machine specifications and formal models, with reference checks, reachability and test evidence recorded beside the machine |
| Existing behavior, changes and open points | Owning specification's review and migration record. The bindings reference the approved model revision |

The [shipment release machine](tests/fixtures/valid/shipment/spec/shipment-release-machine.md)
uses a [release approval event](tests/fixtures/valid/shipment/spec/shipment-release-approved.md)
with a [shared event envelope](tests/fixtures/valid/shipment/spec/shipment-event-envelope.md).
Its [FSL example](spec/formal/shipment-release.fsl) checks the same state,
event and guard outcomes in a finite model.

### Compensations

A process that already has a `## Compensations` section gets a warning when the
section is prose, because nothing is read from it, and an error when it is a list
or a table with other columns than `Step` and `Undoes`.

### What a domain owns

A domain contains its entities. To own all records of a type that another
module declares, such as a customer account, list the type under `## Members`
of a `population` and add a `contains` row from the domain to it. No entity is
needed for such a type.

### Process handoff receivers

Use an optional receiving-role reference to describe a handoff. See
[Add a receiving role to a process step](docs/how-to-add-a-process-receiver.md)
for the table shape, compatibility forms, and extraction command.

## How this module is used

### With quoin (recommended)

```bash
# Install this module as a plugin (from a local checkout)
quoin plugin install path:../spec-objects-business

# List the kinds the installed modules expose
quoin catalog list

# Author new artifacts from these object types
quoin write . --types domain,aggregate_root

# Review/validate the authored artifacts
quoin review
```

See [quoin](https://github.com/agent-ix/quoin).

### With quire-cli directly

Use the Quire CLI and upstream modules pinned in `tools/package.json`
(`make modules`) when checking the operating bindings and event records.
Pass this checkout's `spec_objects_business` directory with `--module` to
select its schemas explicitly. The tested stack is Quire 0.62.1 with engine
0.75.0. Its event occurrence field is a `Timestamp` whose normalized
`type.target` is `{ "kind": "KernelScalar", "value": "Timestamp" }`.

```bash
# Emit an authoring template for a given kind
quire schema domain --module ./spec_objects_business

# Validate Markdown spec artifacts against the module
quire validate spec/**/*.md --module ./spec_objects_business

# Extract structured object bodies from a document
quire extract spec/order-management.md --module ./spec_objects_business
```

See [quire-cli usage instructions](https://github.com/agent-ix/quire-cli#usage-instructions).

## Contract assets

- `typespec/main.tsp` is the only definition of the types: each declaration
  record, its fields, model tables, relations and typed record keys. It
  builds on `@agent-ix/semantic-core` and never redeclares its grammar items.
- `spec_objects_business/schemas/` holds the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it (`make schemas`). Never edit
  them by hand; `make schemas-check` fails when they drift from the source.
- `spec_objects_business/manifest.yaml` is written by hand: the semantic
  block, the fourteen exported object types, the edge types, allowed links,
  construct declarations and Markdown extraction locators.
- `spec_objects_business/templates/` contains one starter Markdown artifact
  per exported type, plus a `<type>.sysml.md` alternate Properties form for
  `entity`, `value_object` and `aggregate_root`.

The `relations` and `members` items of the record schemas reference the
located `RelationDecl` 0.5.0 carrier of filament-core-data, which Quire embeds.
`make semantic-install` fetches that pinned revision
(`scripts/semantic-provider.json`) into `node_modules/.cache` for offline
inspection; no build or test step needs it.

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_business/schemas/ from typespec/main.tsp
make modules        # npm ci in tools/: the pinned Quire CLI and upstream modules
make test           # cargo test: strict Quire validation of tests/fixtures
make native-setup   # build the packer from filament-core-data at FCD_REV
make native-lower   # check native/declarations.json and its samples
make native         # build and verify Rust, TypeScript and Python packages
make lint           # schemas-check, cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs three suites over `tests/fixtures/`. `corpus` validates the
synthetic Business and Process corpus in `valid/` with
`quire validate --okf --strict` and expects no findings; each case in
`invalid/<case>/` replaces or adds a few of those files and must raise every
diagnostic its `expected-diagnostic.txt` names. `templates` checks that the
valid corpus holds every shipped template unchanged and that each
`<type>.sysml.md` template validates in place of its table form. `records`
checks what `quire extract --semantic` reads from the valid corpus.
`tests/fixtures/repos.txt` names the corpus members so `ix://` links resolve
between them. The Cargo package is test-only: it is never published and is
not in the npm package.

To run the IT-002 install and restore test, run `make modules` and use a Quoin
with the semantic installer on `PATH`:

```bash
QUOIN_INSTALL_ROUNDTRIP=1 cargo test --locked --test quoin_install_roundtrip -- --ignored
```

`QUOIN` may name an absolute executable path. `QUOIN_PROCESS_MODULE` may name
another local copy of the Process test module. The test uses a disposable
home, configuration, and module store. Its GitHub example resolves to a local
Git repository. Quoin keeps npm sources unversioned in the registry
(Quoin FR-187), and reinstalling an npm package allocates a new resolved path.
The test covers package argument reconstruction and refuses an npm prior entry
before replacement because the exact offline restore cannot be guaranteed.

To add a rule, add the document to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file and the diagnostic it must
raise. CI (`.github/workflows/ci.yml`) runs the same targets and is
dispatched manually.
