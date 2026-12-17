// SPDX-FileCopyrightText: 2026 Florian Bruniaux
// SPDX-License-Identifier: Apache-2.0
//! Shared admission gate cells of the control coverage matrix (issue #153).
//! See `docs/control-coverage-matrix.md`. Every host label goes through the same
//! `authorize_execution`, so each case runs for the native hosts and for the two
//! provider API labels.
#[path = "../../../tests/support/capability_verifier.rs"]
#[allow(clippy::duplicate_mod)] // Shared fixtures can coexist in one integration test.
mod fixture_proofs;
use std::collections::{BTreeMap, BTreeSet};

use router_adapter_api::*;
use router_types::*;

const HOSTS: [&str; 6] = [
    "codex",
    "claude-code",
    "copilot",
    "opencode",
    "openai-api",
    "anthropic-api",
];

fn model(name: &str) -> ModelId {
    ModelId::parse(name).unwrap()
}

/// Both models are observed with the same effort, so only a restriction or the
/// approval digest can tell them apart.
fn snapshot_at(host: &str, observed_at: u64) -> ValidatedHostObservation {
    let capabilities = ALL_CAPABILITIES.into_iter().collect::<BTreeSet<_>>();
    let models = [model("test-exact-model-v1"), model("test-exact-model-v2")];
    let observation = HostObservation {
        attestations: None,
        schema_version: 1,
        host: HostSnapshot {
            id: "synthetic-coverage".into(),
            harness: HarnessId::parse(host).unwrap(),
            supported_models: models.iter().cloned().collect(),
            supported_efforts: models
                .iter()
                .map(|m| (m.clone(), BTreeSet::from([EffortLevel::High])))
                .collect::<BTreeMap<_, _>>(),
            capabilities: capabilities.clone(),
        },
        capabilities: capabilities
            .into_iter()
            .map(|capability| {
                (
                    capability,
                    CapabilityEvidence {
                        support: CapabilitySupport::Supported,
                        source_ids: BTreeSet::from(["synthetic-runtime".into()]),
                    },
                )
            })
            .collect(),
        evidence: vec![EvidenceSource {
            id: "synthetic-runtime".into(),
            kind: EvidenceKind::HostRuntime,
            observed_version: Some("test-version".into()),
            observed_at_unix_seconds: observed_at,
            content_sha256: "b".repeat(64),
        }],
        observed_at_unix_seconds: observed_at,
        snapshot_hash: String::new(),
    }
    .seal()
    .unwrap();
    fixture_proofs::from_observation(
        observation,
        SnapshotValidation {
            now_unix_seconds: observed_at,
            max_age_seconds: 10,
        },
    )
    .unwrap()
}

fn request(host: &str, mode: ExecutionMode) -> ExecutionRequest {
    ExecutionRequest {
        schema_version: 1,
        receipt_id: "a".repeat(64),
        candidate_id: "candidate-1".into(),
        phase: StageKind::Execute,
        host: HarnessId::parse(host).unwrap(),
        model: model("test-exact-model-v1"),
        effort: EffortLevel::High,
        workspace: "/private/tmp/coverage-fixture".into(),
        source_state: "c".repeat(40),
        scope: vec!["src".into()],
        sandbox: ExecutionSandbox::ReadOnly,
        required_capabilities: BTreeSet::new(),
        tools: ToolSelection::HostPolicy,
        agent: None,
        skills: vec![],
        prompt: "prompt".into(),
        mode,
        target: ExecutionTarget::ExternalWorker,
        allow_degradation: false,
        timeout_ms: 1000,
        max_output_bytes: 8192,
    }
}

fn restrictions() -> EffectiveRestrictions {
    EffectiveRestrictions {
        schema_version: 1,
        sources: vec!["test".into()],
        allowed_models: None,
        allowed_capabilities: None,
        // Writing is allowed by policy so that a changed sandbox reaches the
        // digest comparison and is not refused earlier for another reason.
        allowed_mutations: Some(BTreeSet::from([Mutation::WorkspaceWrite])),
        max_cost_microusd: None,
        max_tokens: None,
        max_concurrency: None,
        preferred_model: None,
        policy_hash: "d".repeat(64),
    }
}

#[test]
fn a_model_outside_the_allowed_models_restriction_is_refused_even_when_observed() {
    for host in HOSTS {
        let snapshot = snapshot_at(host, 100);
        for mode in [ExecutionMode::DryRun, ExecutionMode::Execute] {
            let mut allowed = restrictions();
            // Positive control: the same model is authorized when listed.
            allowed.allowed_models = Some(BTreeSet::from([model("test-exact-model-v1")]));
            let req = request(host, mode);
            let digest = execution_authorization_digest(&req, &snapshot, &allowed).unwrap();
            assert!(
                authorize_execution(req.clone(), &snapshot, &allowed, Some(&digest)).is_ok(),
                "{host} {mode:?}: control"
            );
            for models in [
                BTreeSet::from([model("test-exact-model-v2")]),
                BTreeSet::new(),
            ] {
                let mut denied = restrictions();
                denied.allowed_models = Some(models);
                // A digest computed for the denied restrictions cannot approve it.
                let digest = execution_authorization_digest(&req, &snapshot, &denied).unwrap();
                assert_eq!(
                    authorize_execution(req.clone(), &snapshot, &denied, Some(&digest))
                        .unwrap_err(),
                    AdapterError::ModelUnsupported,
                    "{host} {mode:?}"
                );
            }
        }
    }
}

#[test]
fn execute_approval_is_bound_to_model_tools_agent_sandbox_restrictions_and_snapshot() {
    for host in HOSTS {
        let snapshot = snapshot_at(host, 100);
        let base = request(host, ExecutionMode::Execute);
        let base_restrictions = restrictions();
        let approval =
            execution_authorization_digest(&base, &snapshot, &base_restrictions).unwrap();
        // Positive control: the exact digest authorizes, a missing one does not.
        assert!(
            authorize_execution(base.clone(), &snapshot, &base_restrictions, Some(&approval))
                .is_ok(),
            "{host}: control"
        );
        assert_eq!(
            authorize_execution(base.clone(), &snapshot, &base_restrictions, None).unwrap_err(),
            AdapterError::ApprovalRequired,
            "{host}: missing"
        );
        let request_changes: Vec<(&str, ExecutionRequest)> = vec![
            (
                "another observed model",
                ExecutionRequest {
                    model: model("test-exact-model-v2"),
                    ..base.clone()
                },
            ),
            (
                "tools disabled",
                ExecutionRequest {
                    tools: ToolSelection::Disabled,
                    ..base.clone()
                },
            ),
            (
                "tools allow list",
                ExecutionRequest {
                    tools: ToolSelection::AllowList(vec!["read".into()]),
                    ..base.clone()
                },
            ),
            (
                "named agent",
                ExecutionRequest {
                    agent: Some("reviewer".into()),
                    ..base.clone()
                },
            ),
            (
                "workspace write",
                ExecutionRequest {
                    sandbox: ExecutionSandbox::WorkspaceWrite,
                    ..base.clone()
                },
            ),
            (
                "timeout",
                ExecutionRequest {
                    timeout_ms: 2000,
                    ..base.clone()
                },
            ),
        ];
        for (label, altered) in request_changes {
            assert_eq!(
                authorize_execution(altered, &snapshot, &base_restrictions, Some(&approval))
                    .unwrap_err(),
                AdapterError::ApprovalRequired,
                "{host}: {label}"
            );
        }
        // Restrictions changed after the approval.
        let mut other_policy = base_restrictions.clone();
        other_policy.policy_hash = "e".repeat(64);
        let mut narrowed = base_restrictions.clone();
        narrowed.allowed_models = Some(BTreeSet::from([model("test-exact-model-v1")]));
        for (label, changed) in [("policy hash", other_policy), ("allowed models", narrowed)] {
            assert_eq!(
                authorize_execution(base.clone(), &snapshot, &changed, Some(&approval))
                    .unwrap_err(),
                AdapterError::ApprovalRequired,
                "{host}: {label}"
            );
        }
        // An approval taken on an older observation of the same host.
        let newer = snapshot_at(host, 101);
        assert_ne!(newer.hash(), snapshot.hash());
        assert_eq!(
            authorize_execution(base, &newer, &base_restrictions, Some(&approval)).unwrap_err(),
            AdapterError::ApprovalRequired,
            "{host}: stale snapshot"
        );
    }
}
