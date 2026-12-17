---
adr: "0060"
title: Do not support Claude Advisor in Agent Router yet
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "NO-GO for now on optional Claude Advisor support and its execution evidence (issue #142). No global setting, adapter option or accounting rule is added."
amended_by: []
supersedes: []
superseded_by: []
related: ["0023", "0026"]
---

# ADR 0060: Do not support Claude Advisor in Agent Router yet

## Context

Issue #142 asked for an adopt, revise or reject decision on optional Claude
Advisor support: a second model consulted during a Claude run. The issue states
that the Claude adapter prepares a separate worker with exact model and effort
and has no typed Advisor option, and that the transport decoder reads the outer
assistant model only. At `cebe064` a search for `advisor` in
`crates/adapter-claude/src` finds nothing, consistent with that statement.

The issue also records that native Advisor behavior and account access were not
qualified, that the API exposes `usage.iterations` and per request `max_uses`
but neither proves a CLI wide or session wide cap, and that server side
sub-inference is not an interceptable client send, which matters for the
physical-send bound of ADR 0023 and 0026.

## Decision

NO-GO for now. Agent Router adds no Advisor request type, adapter option,
usage component or fixture set. It does not read ambient Advisor settings as
evidence and does not change global agents, settings, hooks or permissions.

Unmet evidence:

- No independently captured host canary shows the selected surface, pairing and
  invocation.
- No evidence shows that an approved total can be bounded for this surface
  without a client side send to intercept.
- Usage for main, worker and advisor components has not been observed on a real
  surface, so double counting cannot be excluded.

## Reopening trigger

Reopen when an owner names a concrete supported surface (API or CLI, one
pairing) and supplies an independently captured canary for it, or when the
surface exposes a total bound the runtime can enforce. The reopening ADR must
state the authority and accounting contract; paid trials still need the exact
protocol and approval of issue #5.

## Not decided

- Whether Advisor is ever adopted, on which surface, or with which pairing.
- The typed request shape, the states for requested, declined, unavailable and
  unknown advice, and the accounting unit.
- Any rule on fallback when advice is unavailable.
- Whether an alternative tracked budget mode could replace the strict cap
  protocol for this surface.

## Consequences

The Claude path is unchanged. A consultation result still cannot mark an
objective verified, because nothing consumes one. No claim is made that
Advisor is unsafe or unhelpful.
