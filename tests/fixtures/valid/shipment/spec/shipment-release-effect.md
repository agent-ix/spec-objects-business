---
id: release_authorized_shipment
title: ReleaseAuthorizedShipment
type: value_object
object: value_object
---
# [release_authorized_shipment] ReleaseAuthorizedShipment

This release effect names the request and the qualified approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| request_id | UUID | 1..1 | |
| approval_reference | String | 1..1 | minLength: 1 |
