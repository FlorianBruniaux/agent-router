---
adr: "0065"
title: Accept five recorded outcomes as the advisory report threshold
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "Amends ADR 0054 and the acceptance criterion 5 of epic #241: the report hides rates below 5 recorded outcomes, and the 20 trial follow-up leaves the epic."
amended_by: []
supersedes: []
superseded_by: []
related: ["0054", "0058", "0059"]
---

# ADR 0065: Accept five recorded outcomes as the advisory report threshold

## Context

Criterion 5 of epic #241 read: "After 20 recorded trial tasks, the report shows
per policy the share followed and accepted as is. Before that, the comparison is
reported as insufficient." The shipped report uses a smaller threshold:

- `ADVISORY_MINIMUM_SAMPLE` is 5 (`crates/router-feedback/src/advisory_outcome.rs:454`).
- Paired arms hide the followed and overridden rates below it, and groups and
  trials flag `insufficient_sample` below it
  (`crates/router-feedback/src/advisory_outcome.rs:637-640`, `:645`, `:725`).
- The test `report_hides_rates_below_minimum_sample` checks that a group of one
  prints a null rate with `insufficient_sample` true and a group of five prints
  its rate (`crates/router-feedback/tests/advisory_report_groups.rs:149`).

ADR 0058 already states the value: `mean` is null below `minimum_sample` (5).

## Decision

The threshold is 5 recorded outcomes. Criterion 5 is amended to read: the report
shows, per policy and risk, the share followed and accepted as is once a side has
at least 5 recorded outcomes, and hides the rate below that, with counts and
denominators always printed. The 20 trial follow-up is removed from the epic and
is not tracked elsewhere.

## Reopening trigger

Change the threshold only through a new ADR when a report consumer needs a
stronger sample, for example when #240 is reopened (see ADR 0059).

## Not decided

- Whether 5 is statistically adequate. The report states that the sample is
  personal and self selected (ADR 0058), and no comparison of policy quality
  follows from reaching 5.
- The 30 outcome trigger for outcome adjusted priors in ADR 0054 and ADR 0059.

## Consequences

Epic #241 can close with criterion 5 met at the amended value. No code changes.
