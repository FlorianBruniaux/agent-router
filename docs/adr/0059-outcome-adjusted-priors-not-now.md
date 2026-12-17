---
adr: "0059"
title: Do not adjust advisory model priors from recorded outcomes yet
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "NO-GO for now on an outcome-adjusted priors overlay for `stable-v2` advisory routing (issue #240). Decides nothing about a future mechanism."
amended_by: []
supersedes: []
superseded_by: []
related: ["0052", "0054", "0056", "0058"]
---

# ADR 0059: Do not adjust advisory model priors from recorded outcomes yet

## Context

Issue #240 proposed an explicit, hashed overlay file built offline from recorded
advisory outcomes, with integer shrinkage toward the catalog prior, that would
replace catalog quality for matching cells of `stable-v2`. The issue drafted this
as ADR 0056, a number now used by the pairing key decision.

ADR 0052 states that policy learning does not read advisory outcome records
(`docs/adr/0052-advisory-outcome-record.md:78-79`). ADR 0054 compiled `stable-v2`
and deferred a data driven policy: its trigger to revisit is "when #240 has at
least 30 recorded outcomes for `stable-v2` and the owner wants outcome-driven
table changes" (`docs/adr/0054-advisory-stable-v2-policy.md:355-358`).

## Decision

NO-GO for now. No overlay, no builder command and no change to ADR 0052 are
added. `stable-v2` keeps scoring from the catalog alone, and routing keeps
ignoring the outcome store.

Unmet evidence:

- No count of recorded `stable-v2` outcomes that reaches 30 is established. The
  report reads the owner's local store, so this repository cannot show one.
- Outcomes are recorded per plan, so the effect of one stage's model or effort is
  not identifiable from the current records (open question of #240).
- The sample is personal and self selected. The report already says so (ADR 0058,
  fifth interpretation note).

## Reopening trigger

Reopen only when both hold:

- `feedback advisory-report` shows at least 30 recorded outcomes for `stable-v2`;
- the owner asks for outcome driven table changes.

The reopening ADR then chooses the engine again, as ADR 0054 requires: a
plan level, hashed policy artifact with its own bounded delta gate, or the
existing `PhasePolicy` lifecycle.

## Not decided

- Whether outcomes may adjust priors at all, and whether an overlay needs a
  signature like a signed catalog.
- The shrinkage, lower bound, minimum cell count or change cap sketched in the
  issue. They are not adopted.
- The `policy_version` form for an adjusted policy.
- How stage credit is assigned.

## Consequences

No code changes. The 30 outcome threshold of ADR 0054 stays the only recorded
trigger. This ADR does not claim that outcome adjustment would help or hurt.
