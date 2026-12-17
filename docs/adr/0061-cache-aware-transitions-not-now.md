---
adr: "0061"
title: Do not add cache-aware route transition costs yet
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "NO-GO for now on cache-aware route transitions with explicit cost bounds (issue #141). The existing model-switch and cache-affinity terms stay as they are."
amended_by: []
supersedes: []
superseded_by: []
related: ["0019"]
---

# ADR 0061: Do not add cache-aware route transition costs yet

## Context

Issue #141 asked whether a versioned observation and calculation contract for
cache read, cache write and output cost, with a declared continuation horizon,
would improve route selection over the current model-switch and cache-affinity
terms. A cheaper model can have a more expensive next request, and a projected
break-even horizon is not a measured saving or a spend cap.

The issue requires qualified observations from #116 and paired replay from #5
before any activation, and notes that the #195 byte corpus supplies neither
cache hit rates nor money. Outcome measurement exists as a descriptive contract
(ADR 0019) and attributes no saving to a route.

## Decision

NO-GO for now. No cache economics type, pricing provenance field, horizon
parameter or scoring input is added. Existing coordination and switch penalties
are the baseline and are unchanged.

Unmet evidence:

- No measured cache hit rate or cache priced cost for any supported host and
  model exists in the repository.
- No paired replay compares a cache-aware transition with the baseline on
  accepted task quality.
- Provider cache invalidation rules for a supported surface have not been
  established, so none can be copied.

## Reopening trigger

Reopen when both exist: qualified native observations that carry cache read and
write components with model and effort identity, and a paired replay plan under
#5 that reports cost coverage, accepted task quality and transition count. The
reopening ADR names the validating owner crate.

## Not decided

- Which crate would own the contract, and the integer money unit.
- Any default continuation horizon, or how an unknown horizon is refused.
- How model and effort changes are priced separately.
- Whether a final context fit or fallback substitution is rechecked against an
  economic gate. Any future design must recheck all hard constraints.

## Consequences

No code changes. Routing keeps its current terms, and no saving is claimed or
denied.
