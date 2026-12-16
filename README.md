# spec-objects-business

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: tier-2 business ObjectTypes (DDD: domain, entity, value_object, aggregate_root, repository, event, state_machine, process, enumeration)

Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin).

## Document metadata

Use a Quire engine, CLI or Python wheel that supports the manifest's
`core_record` key. Earlier engines reject this manifest. Quire applies
`@agent-ix/quire-record` 1.0.0 and the enterprise classification profile
1.0.0 from `agent-ix/spec-objects-enterprise` to every object type. The
standalone JSON schemas describe closed declaration payloads. Quire combines
them with the shared fields when validating documents.

The [enumeration skeleton](spec_objects_business/skeletons/enumeration.md)
shows three optional frontmatter fields.

```yaml
classification: staff
status: draft
updated: "2026-12-01"
```

Rename frontmatter `audience` to `classification` and choose `staff` or
`leadership`. Quire rejects the old key and leaves the file unchanged.
Use a string for `status` and a quoted calendar date for `updated`.
Standalone documents still require a letter-led `id`, nonempty `type` and
nonempty `title`. IDs may contain single hyphens between segments.

Use Quire CLI 0.56.1 or later to load this module. The registry and document
tests use the Quire 0.67.1 Python wheel pinned in `poetry.lock`.

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-objects-business`.
The package root **is** the Filament module (`manifest.yaml` + schemas/skeletons),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-objects-business
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-objects-business

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-objects-business
```

## Object types provided

| Object | `type:` | Description |
|--------|---------|-------------|
| Domain | `domain` | A bounded context defining what it owns vs. delegates to neighbouring contexts, with an optional entity summary, ERD, and ubiquitous language. |
| Entity | `entity` | An object with a stable identity field plus its typed attributes and their meaning. |
| Value object | `value_object` | An immutable value defined by its components, with equality and validity rules but no identity of its own. |
| Aggregate root | `aggregate_root` | The consistency boundary — root, nested entities, owned value objects, and the invariants the root enforces over them. |
| Nested entity | `nested_entity` | An entity owned by an aggregate root, with parent-local identity whose every mutation is mediated by the parent. |
| Repository | `repository` | The collection-like access point that loads and saves whole aggregates, with each operation's signature, behaviour, and failure semantics. |
| Event | `event` | A domain/integration event whose payload contract is given as a JSON Schema. |
| State machine | `state_machine` | An object lifecycle declared through the States and Transitions tables, with an optional State Field binding. |
| Process | `process` | A workflow/saga with optional state diagrams, specification, and algorithm. With Quire engine 0.63.2 or later, a process step may include an optional `Receiver` SemanticId naming the receiving `RoleSpec` in a `Steps` table. |
| Enumeration | `enumeration` | A controlled label vocabulary (state names, kinds, codes) as a `Value | Description` table referenced by exact string. |
| Schedule | `schedule` | The timing intent of one process: a time basis (`local-recurrence`, `elapsed-from-event` or `business-day-rule`), an RFC 5545 rule, IANA time zone or ISO 8601 duration, the expected output, and what happens on delay, with one owning `RoleSpec`. A `process` may add an optional `## Timers` table (`Step \| Kind \| Value`) of BPMN `timeDate`, `timeDuration` or `timeCycle` timers. |

### State machine binding

To bind a state machine to the property that holds its current state, add a
`## State Field` section. Put one property name on its own line in backticks.
Name a field the machine declares in `## Properties` or an effective inherited
field. For the OrderLifecycle skeleton, use `` `current_state` ``. Omit the
section for an unbound machine.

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

```bash
# Emit an authoring skeleton for a given kind
quire schema domain --module ./spec_objects_business

# Validate Markdown spec artifacts against the module
quire validate spec/**/*.md --module ./spec_objects_business

# Extract structured object bodies from a document
quire extract spec/order-management.md --module ./spec_objects_business
```

See [quire-cli usage instructions](https://github.com/agent-ix/quire-cli#usage-instructions).

## Development

This project uses Python 3.13+ and [Poetry](https://python-poetry.org/), with `spec_objects_business` at the repository root. Git tags determine the package version dynamically. Dispatch the GitHub Actions CI workflow manually to run tests and lint. Set the `publish` input to publish the wheel and source distribution to the PyPI-compatible Google Artifact Registry after the checks pass.

The aggregate schema tests use strict indexed validation through Quire CLI.
Install `@agent-ix/quire-cli@0.56.1` on `PATH` to match the CI toolchain and
the Quire 0.67.1 engine pinned in the Poetry lock.

```bash
make install                  # install deps into the Poetry venv
make semantic-install         # install pinned TypeSpec and semantic-core packages
make test                     # run pytest
make lint                     # ruff + black check
make format                   # ruff + black format
make build                    # build wheel + sdist under dist/
make update-lock              # update poetry.lock
make use-local p=<name>       # switch a dep to local pypi.ix
make use-upstream p=<name>    # switch a dep back to upstream
make local-publish            # build + publish to local pypi.ix
```

Run `make semantic-install` to install the pinned TypeSpec toolchain and fetch
the pinned filament-core-data provider into `node_modules/.cache`. The schema
tests resolve those resources offline. Quire 0.67.1 supplies the located
relationship rows and typed record projections the integration tests verify.

Required CI secrets/vars: `GCP_PYPI_KEY`, `GCP_REGION`, `GCP_PROJECT_NAME`, `GCP_PYPI`.
