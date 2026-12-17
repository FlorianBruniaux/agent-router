---
adr: "0062"
title: Do not support a Claude Code mod or parent-request routing yet
status: accepted
created: 2026-12-17
last_modified: 2026-12-17
scope: "NO-GO for now on both parts of issue #124: an advisory Claude Code mod companion, and routing of parent conversation requests. The finite Codex path is unaffected."
amended_by: []
supersedes: []
superseded_by: []
related: ["0026"]
---

# ADR 0062: Do not support a Claude Code mod or parent-request routing yet

## Context

Issue #124 asked two separate questions: accept an explicitly loaded advisory
Claude Code mod that shows route, budget and event views, and decide whether a
mod may rewrite the model of parent conversation requests (`turn.step`).

Agent Router rejects the parent conversation as an execution target:
`validate` returns `AdapterError::Unsupported("parent-model-change")` for
`ExecutionTarget::ParentConversation`
(`crates/router-adapter-api/src/execution.rs:653-655`). The issue records one
disposable native session on Claude Code 2.1.289 that loaded a mod, a schema
type error, and a correction covered by 8 offline tests. Corrected native
rendering and any routed model call are recorded there as not verified.

## Decision

NO-GO for now, on both parts.

- Advisory companion: no mod is built, packaged or documented as supported.
- Parent-request routing: the rejection above stays. No contract for receipt
  validation before forwarding, cancellation, fallback or independently
  captured execution identity is written.

Unmet evidence:

- No second native session shows the corrected rendering, and no malformed,
  oversized, truncated, stale or no-route output has been run natively.
- No approved parent contract exists, and no trusted capture outside the mod's
  middleware chain exists to prove actual model and effort.
- Permission, tool approval and global hook installation are outside what the
  mod may do, and none was qualified.

## Reopening trigger

Reopen the companion part when an owner supplies a pinned Claude Code version
with a native rendering check that passes on the cases above. Reopen the
parent routing part only with a written parent contract and an independent
capture design. Neither reopening authorizes a model call.

## Not decided

- Whether a mod is ever acceptable under the core installation doctrine.
- Whether `turn.step` rewriting is feasible or safe.
- Any change to the existing `Unsupported` parent entry.
- Anything about the finite Codex path, which does not depend on this.

## Consequences

No code changes. A mod supplied hash or usage object remains outside the
evidence Agent Router accepts.
