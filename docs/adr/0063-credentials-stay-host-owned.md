---
adr: "0063"
title: Keep provider credentials host-owned and build no credential broker
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "Decision on issue #154: provider credentials stay owned by the host or caller and no scoped credential broker is built. Not a security claim about any host's storage."
amended_by: []
supersedes: []
superseded_by: []
related: ["0014", "0022"]
---

# ADR 0063: Keep provider credentials host-owned and build no credential broker

## Context

Issue #154 proposed a bounded broker that keeps agent identity separate from
upstream API keys, with per principal and service bindings, generations, expiry,
revocation and rotation checked at the send boundary.

Today the loopback transport receives its credential from its caller
(`docs/adr/0014-loopback-provider-transport.md`), and ADR 0014 lists "Runtime
wiring, credential broker and revocation" among the work left (line 122). ADR
0022 requires an external tool boundary for provider egress. Native hosts
already own their credentials.

## Decision

Credentials stay host-owned. Agent Router builds no credential broker, stores no
upstream secret, adds no generation, expiry or revocation records, and does not
discover native host secrets. A caller that supplies a credential to a transport
remains responsible for its custody.

Unmet evidence for a broker:

- No supported provider send path exists that Agent Router owns and that needs
  custody it cannot leave to the host.
- No selected execution entry requires a secret to cross from Agent Router to a
  child process.

## Reopening trigger

Reopen when an owner approves a real provider transport that Agent Router itself
sends through, so that credential custody cannot stay with the host. The
reopening ADR then states authority, secret custody, minimal scope, destination
binding and rotation, and specifies the seam with the physical-send admission
of #133.

## Not decided

- How a future broker would bind principals, services, generations or
  destinations.
- Offline fixtures for cross principal denial, stale generation races or
  rotation. None are written.
- Any OAuth or automatic secret discovery.
- Whether any host stores credentials safely. This ADR only records that
  Agent Router does not take that role.

## Consequences

ADR 0014 keeps listing the broker as not done, and now also as a decided
non-goal until the trigger above. Child inputs, receipts and logs keep
carrying no secret value because none is handled.
