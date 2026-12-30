---
id: shipment_release_machine
title: ShipmentReleaseMachine
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://example-org/shipment/shipment_request
  - type: consumes
    target: ix://example-org/shipment/shipment_requested
  - type: consumes
    target: ix://example-org/shipment/shipment_release_approved
  - type: consumes
    target: ix://example-org/shipment/shipment_request_expired
  - type: raises
    target: ix://example-org/shipment/shipment_released
operating_contract:
  owner: ix://example-org/shipment/SHIP
  subject: ix://example-org/shipment/shipment_request
  common_contract: ix://example-org/shipment/FR-923
  common_revision: "1"
  initial_state: Receiving
  terminal_states: [Released, Expired]
  actors:
    - id: handler
      authority: ix://example-org/shipment/SHIP
  transitions:
    - id: shipment_receive
      operation: receive
      guard_mode: unconditional
      event: ix://example-org/shipment/shipment_requested
      actor: handler
      permitted_effects: []
      emitted_events: []
    - id: shipment_approve
      operation: approve
      guard_mode: clause
      event: ix://example-org/shipment/shipment_release_approved
      actor: handler
      permitted_effects:
        - ix://example-org/shipment/release_authorized_shipment
      emitted_events:
        - ix://example-org/shipment/shipment_released
    - id: shipment_expire
      operation: expire
      guard_mode: unconditional
      event: ix://example-org/shipment/shipment_request_expired
      actor: handler
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: ReleaseEvidenceAvailable
      evidence:
        - fact: ix://example-org/shipment/shipment_release_approved
          authority: ix://example-org/shipment/SHIP
          freshness_rule: ix://example-org/shipment/FR-923-AC-1
      on_unknown: wait-for-evidence
  clocks:
    - id: release_window
      authority: ix://example-org/shipment/SHIP
      starts_on: ix://example-org/shipment/shipment_requested
      expires_as: ix://example-org/shipment/shipment_request_expired
      duration_rule: ix://example-org/shipment/FR-923-AC-2
      cancel_on:
        - ix://example-org/shipment/shipment_released
---
# [shipment_release_machine] ShipmentReleaseMachine

A received shipment request can be released with current approval evidence
or become expired through the deadline event.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| release_evidence_current | Boolean | 1..1 | |

## Invariants

### ReleaseEvidenceAvailable

```filament
self.release_evidence_current = true
```

## Operations

### receive

Record receipt of the shipment request.

### approve

Release the shipment when the recorded approval evidence is current.

Pre: ReleaseEvidenceAvailable

### expire

Record expiry from the declared clock event.

## States

| State | Description |
|---|---|
| Receiving | A shipment request may be received |
| AwaitingRelease | The request awaits current approval evidence or expiry |
| Released | The shipment request has been released |
| Expired | The request ended through its declared deadline |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Receiving | AwaitingRelease | receive | | |
| AwaitingRelease | Released | approve | ReleaseEvidenceAvailable | |
| AwaitingRelease | Expired | expire | | |
