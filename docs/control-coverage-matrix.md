# Control coverage matrix (issue #153)

This document maps each acceptance criterion of issue #153 over the execution
paths of Agent Router to the test that proves it, or to an explicit mark with
its reason. Grob's alternate-path defects are regression scenarios here, not
evidence that Agent Router has them. It adds no DLP engine, fan-out, judge or
real-provider integration, and a passing offline test is not native
qualification.

Base: `cebe064`. Test references are `path::name` from the repository root. A
module inside `crates/router-runtime/tests/runtime.rs` is written
`runtime.rs::module::name`. Every referenced test was run on this base with
`--exact` unless its row says otherwise.

## Dispositions

- `covered`: the cited test fails when the stated control is removed, or the
  control is a type-level property named as such.
- `covered (partial)`: only the listed part is asserted. The rest is a gap row.
- `new`: added with #153 in this change. Its mutation check is in
  "Verification method".
- `gap`: the control is absent at that boundary. It needs a product change, so
  it is documented with a follow-up and not fixed here.
- `unsupported`: the path has no such operation, so there is nothing to test.
- `not applicable`: the control cannot occur at that boundary.
- `not inventoried`: not looked at in this change. This is not a claim.
- `exists, not run here`: the test exists but is ignored or needs a native
  host. It is not counted.

## Execution surfaces

| Surface | What it is | Provider credential held by Agent Router |
| --- | --- | --- |
| N1 native worker | `router-runtime` review, approve and execute of a host process through the adapters `codex`, `claude-code`, `copilot` and `opencode` | no, the native host holds its own |
| N2 finite client | owned native client, finite entry and subscription relay (`finite_client`, `finite_entry`) | not inventoried |
| N3 application and resume | local write of a verified candidate and `finite-resume`. It starts no worker and sends nothing | no |
| B1 provider API transport | `router-bridge-contract` loopback transport to an OpenAI or Anthropic shaped endpoint | yes, a `Secret` per transport |
| D1 decision backend | sidecar ranking over HTTP. Not an execution path. See `docs/claude-router-regression-matrix.md` rows T05 and T13 | no |

B1 is off by default (`loopback-transport` feature). A search for
`ProviderTransport` finds no caller outside its own tests and
`docs/provider-transport.md`, so no product command reaches it today. Its cells
describe the library contract.

Columns below are the four phases of the issue: preparation, dispatch, retry and
response. Dispatch means the physical send or spawn.

## Matrix

### 1. Missing approval prevents the guarded send or spawn

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 | covered: `crates/adapter-claude/tests/conformance.rs::shared_execute_approval_binds_receipt_source_scope_model_and_prompt` (`codex`, `claude-code`: `ApprovalRequired` without a digest) and `crates/adapter-copilot/tests/conformance.rs::execute_approval_is_exact_and_cannot_reconfigure_parent` (`copilot`, `opencode`). New, all six host labels: `crates/router-adapter-api/tests/control_coverage.rs::execute_approval_is_bound_to_model_tools_agent_sandbox_restrictions_and_snapshot` | covered (partial): `crates/router-runtime/tests/runtime.rs::explicit_approval_and_unknown_sandbox_fail_closed` (a wrong digest gives `RuntimeError::Approval` and no worktree is created). Spawning without an approval is prevented by type: `Runtime::execute` takes the handle that only `approve` returns. No runtime test constructs the missing case | covered: `crates/agent-router-cli/tests/execution.rs::plain_approve_on_a_failed_run_requires_retry_approve` and `::retry_without_approve_is_a_read_only_preview` | not applicable |
| N2 | covered: `runtime.rs::finite_client_binding::runtime_finite_approval_refuses_the_preparation_digest_alone` (the preparation digest alone is refused, run stays `AwaitingApproval`, 0 attempts) and `crates/router-runtime/tests/finite_client.rs::wrong_review_digest_cannot_approve` | covered: same two tests, no attempt starts | not inventoried | not applicable |
| N3 | not applicable: no send | covered (partial): `runtime.rs::application_recovery::unknown_objective_never_authorizes_application` (no write), `crates/agent-router-cli/tests/finite_resume.rs::resume_requires_existing_runtime_and_never_creates_a_registry` (an unapproved resume fails and creates no store) | unsupported: resume never retries a worker | not applicable |
| B1 | new: same `control_coverage.rs` test, host labels `openai-api` and `anthropic-api` | gap G1: `ProviderTransport::execute` never reads the request mode, so a `DryRun` request, which needs no approval digest, is sent. The loopback fixture does exactly that | unsupported: the transport has no retry (a search of `integrations/bridge-contract/src/transport.rs` and `transport/http.rs` finds only `Retry-After` parsing) | not applicable |

### 2. Stale approval prevents the guarded send or spawn

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 | new: the same `control_coverage.rs` test refuses an approval taken on an older observation of the same host, and one taken under other restrictions | covered: `runtime.rs::source_change_after_approval_blocks_launch` (state `Blocked`, no launch) | covered: `execution.rs::retry_approve_with_a_digest_from_before_the_run_changed_is_refused` and `crates/router-runtime/tests/retry_preview.rs::retry_approved_refuses_and_persists_nothing_when_the_run_changed_since_the_preview` | not applicable |
| N2 | covered: `finite_client.rs::stale_future_or_historical_proof_cannot_validate_preparation` | covered: `runtime.rs::finite_client_binding::runtime_finite_validation_refuses_expired_evidence_and_cancelled_approval` | not inventoried | not applicable |
| N3 | not applicable | covered: `runtime.rs::application_recovery::a_different_commit_with_identical_source_bytes_refuses_the_old_approval` | unsupported | not applicable |
| B1 | new: as N1 | gap G1: the transport receives a `ValidatedExecutionRequest` and has no clock, so the age of the authorization is not checked at the send | unsupported | not applicable |

### 3. Invalid request binding prevents the guarded send or spawn

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 | covered: `runtime.rs::changing_prompt_rejects_resume_definition_and_forged_receipt` | covered: `runtime.rs::approved_helper_replacement_and_missing_digest_are_rejected_before_execution` | covered: `retry_preview.rs::preview_retry_persists_nothing_and_predicts_the_real_retry_digest` (the retry digest is the predicted one) and `execution.rs::retry_with_a_wrong_digest_is_refused_and_changes_nothing` | not applicable |
| N2 | covered: `finite_client.rs::changed_task_scope_model_effort_or_host_refuse` | covered: `finite_client.rs::wrong_endpoint_is_refused_before_any_preparation` | not inventoried | not applicable |
| B1 | covered: `integrations/bridge-contract/tests/loopback.rs::the_received_request_verifier_names_each_corrupted_field` (a fake host receives the request and each altered field is named) | covered: `loopback.rs::an_envelope_changed_after_signing_is_refused_before_any_connection` (no connection, `assert_no_connection`). New: `loopback.rs::a_prepared_request_is_refused_for_another_authorization_before_any_connection` (a prepared request replayed under another policy, prompt, effort or receipt gets `Envelope` and the listener sees no connection, with a positive control) | unsupported | not applicable |

### 4. Disallowed provider or model selection prevents the guarded send or spawn

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 | covered (partial): `crates/adapter-claude/tests/conformance.rs::shared_gate_rejects_unknown_model_effort_permissions_paths_and_parent` asserts only a model the host did not observe. New: `crates/router-adapter-api/tests/control_coverage.rs::a_model_outside_the_allowed_models_restriction_is_refused_even_when_observed` asserts the `allowed_models` restriction for six host labels, in dry-run and execute mode, with a positive control. Layering: `crates/router-workflow/tests/contracts.rs::task_override_cannot_expand_restricted_models_mutations_or_budget` | not inventoried beyond preparation: a request that fails the gate has no `ValidatedExecutionRequest`, so no run is created | not inventoried (secondary route model selection: `runtime.rs::activated_secondary_cannot_bypass_sandbox_or_request_permissions` exists and was not run) | gap G2: a served model outside the allowed set is recorded as evidence and not refused |
| N2 | covered: `crates/agent-router-cli/tests/finite_entry.rs::unknown_model_or_effort_refuses_before_native_preparation` | covered: `finite_client.rs::changed_task_scope_model_effort_or_host_refuse` | not inventoried | gap G2 |
| B1 | covered: `loopback.rs::an_endpoint_approved_for_another_provider_is_refused_without_connecting` (endpoint and adapter for another provider, no connection). New: `loopback.rs::a_provider_label_that_does_not_match_the_adapter_cannot_be_prepared` | covered: same endpoint test, plus `loopback.rs::only_loopback_ip_endpoints_with_a_port_are_approved` | unsupported | gap G2 |

### 5. Credential echo in response structures is refused and absent from errors, evidence and artifacts

The detection coverage is the one documented in `docs/provider-transport.md`
(Redaction, Exact limits). Covered forms: raw, JSON escaped, base64, percent
encoded and hex, in any case where the form allows it, split between TCP chunks,
between `data:` lines or between deltas of one JSON path. Not detected, so not
tested as refused: rot13, insertion inside the value, compression, two-step
encodings, a value split across strings at different JSON paths, case variants of
non-ASCII characters and response headers. A refusal here never asserts more
than the covered forms.

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1, N2 | covered (partial): `execution.rs::approval_binds_environment_values_without_exposing_secrets` (environment values bind the approval without appearing in it) | not applicable: Agent Router passes no credential of its own | not applicable | gap G3: child output is not scanned for a credential value, and the issue excludes a DLP engine |
| B1, OpenAI shape | not applicable | not applicable | unsupported | covered: `loopback.rs::a_response_that_carries_the_secret_in_any_covered_form_is_refused` (every shape of `secret_streams`: 19), `::a_secret_split_between_two_tcp_chunks_is_still_refused`, control `::a_response_without_the_secret_is_accepted_as_a_control`. Errors carry no secret or body: `::http_errors_are_normalized_without_response_data` (a 4xx or 5xx body that echoes the secret, both hosts) and `::debug_output_never_shows_the_credential`. Evidence: a refusal returns no evidence. Persisted artifacts: not applicable, the transport writes nothing (a search of `integrations/bridge-contract/src` finds no `std::fs` or `File`) |
| B1, Anthropic shape | not applicable | not applicable | unsupported | new: `loopback.rs::an_anthropic_response_that_carries_the_secret_is_refused_in_every_structure` (text, thinking and tool input deltas, base64, hex, an `error` event message and the `message_start` model label, each with a no-secret control of the same shape) and `::an_anthropic_secret_split_between_two_deltas_is_refused` |

### 6. Unsupported tool-bearing requests are rejected before dispatch

Tool support has its own approval and content-boundary tests only where it is
supported. Here that is the Claude `--tools` list and the Copilot
`--available-tools` list.

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 `codex` | covered: `crates/adapter-claude/tests/conformance.rs::native_tool_selection_never_silently_broadens` (disabled and allow list give `Unsupported("tool-selection")`) | covered by structure: a rejected request produces no `PreparedRun`, so nothing can be spawned | unsupported | not applicable |
| N1 `opencode` | covered: `crates/adapter-copilot/tests/conformance.rs::tool_restrictions_fail_closed_even_when_worker_degradation_is_allowed` | as above | unsupported | not applicable |
| N1 `claude-code`, `copilot` | supported: the first test above proves the Claude argument shape, the second proves Copilot `--available-tools` and no `--allow-*` flag. Approval binding of a changed tool selection: new `control_coverage.rs::execute_approval_is_bound_to_model_tools_agent_sandbox_restrictions_and_snapshot`. Content-boundary tests of the tool bodies: not inventoried | as above | not inventoried | not inventoried |
| N2 | not inventoried (the owned MCP startup is a separate fixed server: `finite_client.rs::owned_mcp_startup_has_only_the_fixed_server_and_no_authentication`, not run here) | not inventoried | not inventoried | not inventoried |
| B1 | covered: `loopback.rs::unsupported_request_surfaces_are_refused_before_a_body_exists` (host policy tools, allow list and named agent, both providers) | covered by structure, as above | unsupported | not applicable |

### 7. A requested alias is not promoted to a verified executed-model identity

| Surface | Preparation | Dispatch | Retry | Response |
| --- | --- | --- | --- | --- |
| N1 `claude-code` | not applicable | not applicable | not inventoried | covered: `crates/adapter-claude/tests/claude_router_regression.rs::t07_requested_alias_is_not_promoted_to_the_served_model` and `::t07_mixed_served_models_stay_separate_and_effort_stays_unknown` |
| N1 `copilot`, `opencode` | not applicable | not applicable | not inventoried | covered: `crates/adapter-copilot/tests/stream.rs::cli_result_completes_transport_but_never_proves_execution_identity_or_objective`, `::sdk_idle_and_usage_are_not_cli_terminal_or_model_evidence`, `crates/adapter-opencode/tests/stream.rs::complete_stream_keeps_transport_and_objective_separate_and_redacts_content` (no executed model without evidence) |
| N1 `codex` | not applicable | not applicable | not inventoried | not inventoried: no executed-model test in `crates/adapter-codex`. The decoder is shared with Claude (`crates/router-adapter-api/src/execution.rs`) |
| N1 CLI run | not applicable | not applicable | not applicable | exists, not run here: `crates/agent-router-cli/tests/native_execution.rs::native_cli_review_run_feedback_verify_and_private_outputs` asserts an empty `executed_models` and `model.runtime_unknown` (`#[ignore]`, needs the native sandbox) |
| B1 | not applicable | not applicable | unsupported | covered: `integrations/bridge-contract/tests/native.rs::sse_protocols_normalize_metadata_without_promoting_text_claims` and `loopback.rs::nominal_stream_is_decoded_and_the_verified_body_is_sent` (the served label differs from the requested model and only the served label is reported). New: `loopback.rs::a_response_without_a_usable_model_label_never_inherits_the_requested_model` (no label, an unsafe label and a label at the wrong path give empty `executed_models`, `model.runtime_unknown` and no requested model in the evidence, both providers, with a positive control) |

### 8. Positive controls, fake hosts and observable no-effect

Every new test pairs its refusal with a positive control on the same fixture.
The B1 tests use a fake loopback host and assert the absence of a connection
(`assert_no_connection`) or the exact `TransportError`. The gate tests assert
the exact `AdapterError`. An error string alone is not the assertion.

### 9. Physical-send admission (#133)

Physical-send admission, per-send bounds, retry accounting and settlement belong
to #133 and stay there. Existing tests it owns, not inventoried here:
`crates/agent-router-cli/tests/admission.rs` and
`runtime.rs::two_hosts_bound_to_one_provider_share_provider_capacity`. This
matrix links to them and adds no admission implementation.

## Gaps and proposed follow-ups

| Id | Gap | Why it needs a product change | Proposed follow-up |
| --- | --- | --- | --- |
| G1 | `ProviderTransport::execute` sends any `ValidatedExecutionRequest`, whatever its mode and age. `DryRun` and `Shadow` need no approval digest (`crates/router-adapter-api/src/execution.rs`, `authorize_execution`). `integrations/README.md` says previews must not spawn, and the supervisor is responsible for that, but the transport is the physical send | a check on `mode == Execute` in `prepare` or `execute`, and a decision about authorization age | refuse a non-`Execute` request before any connection and move the loopback fixture to an `Execute` request with its digest. Track under #133 |
| G2 | the served model is recorded as evidence only. Nothing refuses or flags a served model outside the allowed set or different from the requested one (`executed_models` is read only by a feedback constructor in `crates/agent-router-cli/src/execution_feedback.rs`) | a policy decision on what a mismatch does to a run | decide whether a mismatch is a failed run, a flag or evidence only, then test it. Needs an owner |
| G3 | no scan of native child output for a credential value | a redaction or DLP boundary, excluded by the issue | open an issue only if a native path ever holds a provider credential |
| G4 | not inventoried: retry cells of N2, retry model selection, codex executed-model decoding, tool content-boundary tests, subscription relay cells | not a product gap, only unread | read each owner (#133, #143, #195) and fill the cells |

## Verification method

Each new test was checked against a temporary source mutation, reverted with
`git checkout` afterwards (`git status` showed only the new and edited test
files).

| Test | Mutation | Result |
| --- | --- | --- |
| `control_coverage.rs::a_model_outside_the_allowed_models_restriction_is_refused_even_when_observed` | delete the `allowed_models` clause in `authorize_execution` | fails |
| `control_coverage.rs::execute_approval_is_bound_to_model_tools_agent_sandbox_restrictions_and_snapshot` | drop `restrictions` from the authorization digest | fails at the restrictions case |
| same | drop the snapshot hash from the digest | fails at the stale snapshot case |
| same | `#[serde(skip_serializing)]` on `ExecutionRequest.tools` | fails at the tools case |
| `loopback.rs::an_anthropic_*` (2 tests) | scan the response for the secret only for the OpenAI provider | both fail, the 41 other loopback tests pass |
| `loopback.rs::a_response_without_a_usable_model_label_never_inherits_the_requested_model` | drop the `model.runtime_unknown` entry; move the OpenAI label path to `/model`; drop the `safe_identifier` filter | fails in each case |
| `loopback.rs::a_prepared_request_is_refused_for_another_authorization_before_any_connection` | remove the `authorization_digest` comparison in `verify_provider_request` | fails at the policy case |
| `loopback.rs::a_provider_label_that_does_not_match_the_adapter_cannot_be_prepared` | remove the host label comparison in `prepare` | fails |

Not detected, and why:

- Removing only the `context_sha256` comparison in `verify_provider_request`
  changes nothing: every change to the request that alters the context also
  alters the authorization digest, so the two checks guard each other.
- At dispatch, a host label that does not match the adapter is also refused by
  `verify_provider_request` (`BridgeError::Signature`), so the `prepare` check is
  double guarded. The test asserts the earlier one.
- The model, agent, sandbox and timeout cases of the approval-binding test were
  not mutated one by one. They share the digest mechanism that the tools,
  restrictions and snapshot mutations exercise.
- The digest variant used when capability acceptances are present
  (`execution-authorization:v2`) is not covered by the new test.
