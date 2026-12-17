---
adr: "0064"
title: Drop the full direct versus ACP comparison matrix
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "Amends ADR 0026. The equivalent direct versus ACP scenario matrix of issue #131 is no longer owed. ADR 0023 (NO-GO for unmodified interfaces) and ADR 0026 (dedicated direct client) stand."
amended_by: []
supersedes: []
superseded_by: []
related: ["0023", "0026"]
---

# ADR 0064: Drop the full direct versus ACP comparison matrix

## Context

ADR 0023 records a NO-GO for unmodified Codex app-server and codex-acp under the
physical-send admission contract. ADR 0026 selects a dedicated direct Codex
client with a local broker. Its evidence includes nine ACP component
observations that are "not nine equivalent full ACP/native sessions" (ADR 0026,
"Evidence for the choice"), and its "Reopening" section says a repaired ACP path
"may be reconsidered with the same contract and a complete comparison". Issue
#131 kept a complete equivalent direct and ACP matrix, with pinned versions, as
an open acceptance item.

The direct client path has since been qualified and used on its own terms in the
finite Linux work. The matrix would exercise ACP sessions that no decision
depends on.

## Decision

The full direct versus ACP scenario matrix is dropped as an open obligation.

- ADR 0023 stays the standing NO-GO for unmodified interfaces.
- ADR 0026 stays the standing selection of the dedicated direct client.
- The nine ACP observations stay what they are: component evidence, not
  equivalent sessions. They are not relabelled.

The sentence of ADR 0026 that asks for a complete comparison applies only if
someone proposes a repaired ACP path. That proposal defines its own scenarios
and pinned versions then. Nothing is owed now.

## Reopening trigger

A proposal to use ACP or another unmodified interface as an owned entry.

## Not decided

- Whether ACP is ever acceptable. The NO-GO of ADR 0023 is unchanged.
- The optional optimizer submission and reconciliation interface of issue #131.
  It stays with the #120 export contract and is not established.
- Any claim of general daily support for the direct client.

## Consequences

Issue #131 can close on ADR 0023 and ADR 0026. The comparison matrix files under
`docs/bench/owned-entry-2026-10-07` and `docs/bench/owned-entry-qualification-2026-10-08`
stay as dated evidence.
