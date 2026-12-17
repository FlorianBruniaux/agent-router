// SPDX-FileCopyrightText: 2026 Florian Bruniaux
// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "loopback-transport")]
//! Loopback transport tests. Each fake server carries one defect.
#[path = "../../../tests/support/capability_verifier.rs"]
#[allow(clippy::duplicate_mod)]
mod fixture_proofs;
use router_adapter_api::*;
use router_bridge_contract::transport::*;
use router_bridge_contract::*;
use router_types::*;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const SECRET: &str = "sk-te\"st\\vAlue-9x";

fn validated_with(
    host: &str,
    timeout_ms: u64,
    max_output_bytes: usize,
    tweak: impl FnOnce(&mut ExecutionRequest),
) -> ValidatedExecutionRequest {
    validated_under_policy(host, timeout_ms, max_output_bytes, tweak, &"d".repeat(64))
}

fn validated_under_policy(
    host: &str,
    timeout_ms: u64,
    max_output_bytes: usize,
    tweak: impl FnOnce(&mut ExecutionRequest),
    policy_hash: &str,
) -> ValidatedExecutionRequest {
    let model = ModelId::parse("exact-test-model").unwrap();
    let observation = HostObservation {
        attestations: None,
        schema_version: 1,
        host: HostSnapshot {
            id: "synthetic".into(),
            harness: HarnessId::parse(host).unwrap(),
            supported_models: BTreeSet::from([model.clone()]),
            supported_efforts: BTreeMap::from([(
                model.clone(),
                BTreeSet::from([
                    EffortLevel::Minimal,
                    EffortLevel::High,
                    EffortLevel::Xhigh,
                    EffortLevel::Max,
                ]),
            )]),
            capabilities: BTreeSet::from([Capability::Tools]),
        },
        capabilities: BTreeMap::from([(
            Capability::Tools,
            CapabilityEvidence {
                support: CapabilitySupport::Supported,
                source_ids: BTreeSet::from(["synthetic".into()]),
            },
        )]),
        evidence: vec![EvidenceSource {
            id: "synthetic".into(),
            kind: EvidenceKind::HostRuntime,
            observed_version: Some("test".into()),
            observed_at_unix_seconds: 10,
            content_sha256: "a".repeat(64),
        }],
        observed_at_unix_seconds: 10,
        snapshot_hash: String::new(),
    }
    .seal()
    .unwrap();
    let snapshot = fixture_proofs::from_observation(
        observation,
        SnapshotValidation {
            now_unix_seconds: 10,
            max_age_seconds: 10,
        },
    )
    .unwrap();
    let mut request = ExecutionRequest {
        schema_version: 1,
        receipt_id: "b".repeat(64),
        candidate_id: "candidate".into(),
        phase: StageKind::Execute,
        host: HarnessId::parse(host).unwrap(),
        model,
        effort: EffortLevel::High,
        workspace: "/private/tmp/PRIVATE_WORKSPACE".into(),
        source_state: "c".repeat(40),
        scope: vec![],
        sandbox: ExecutionSandbox::ReadOnly,
        required_capabilities: BTreeSet::new(),
        tools: ToolSelection::Disabled,
        agent: None,
        skills: vec![],
        prompt: "PRIVATE_PROMPT".into(),
        mode: ExecutionMode::DryRun,
        target: ExecutionTarget::ExternalWorker,
        allow_degradation: false,
        timeout_ms,
        max_output_bytes,
    };
    tweak(&mut request);
    let restrictions = EffectiveRestrictions {
        schema_version: 1,
        sources: vec![],
        allowed_models: None,
        allowed_capabilities: None,
        allowed_mutations: Some(BTreeSet::new()),
        max_cost_microusd: None,
        max_tokens: None,
        max_concurrency: None,
        preferred_model: None,
        policy_hash: policy_hash.into(),
    };
    authorize_execution(request, &snapshot, &restrictions, None).unwrap()
}

struct Setup {
    host: &'static str,
    kind: SupplementalBridgeKind,
    adapter: &'static dyn ProviderAdapter,
    validated: ValidatedExecutionRequest,
    prepared: PreparedProviderRequest,
    key: [u8; 32],
}

const HOSTS: [&str; 2] = ["openai-api", "anthropic-api"];

fn setup(host: &'static str) -> Setup {
    setup_with(host, 5_000, 8192)
}

fn setup_with(host: &'static str, timeout_ms: u64, max_output_bytes: usize) -> Setup {
    setup_tweaked(host, timeout_ms, max_output_bytes, |_| {})
}

fn setup_tweaked(
    host: &'static str,
    timeout_ms: u64,
    max_output_bytes: usize,
    tweak: impl FnOnce(&mut ExecutionRequest),
) -> Setup {
    let authority = EnvelopeAuthority::from_seed(&[7; 32]);
    let (adapter, kind): (&'static dyn ProviderAdapter, _) = if host == "openai-api" {
        (
            &OpenAiResponsesAdapter,
            SupplementalBridgeKind::OpenAiCompatibleApi,
        )
    } else {
        (
            &AnthropicMessagesAdapter,
            SupplementalBridgeKind::AnthropicCompatibleApi,
        )
    };
    let validated = validated_with(host, timeout_ms, max_output_bytes, tweak);
    let prepared = adapter
        .prepare(&validated, &authority, "run-1", TOKEN_CEILING)
        .unwrap();
    Setup {
        host,
        kind,
        adapter,
        validated,
        prepared,
        key: authority.verification_key(),
    }
}

impl Setup {
    fn run(
        &self,
        addr: SocketAddr,
        cancel: &CancelToken,
    ) -> Result<RuntimeEvidence, TransportError> {
        self.run_prepared(&self.prepared, addr, cancel)
    }
    fn run_prepared(
        &self,
        prepared: &PreparedProviderRequest,
        addr: SocketAddr,
        cancel: &CancelToken,
    ) -> Result<RuntimeEvidence, TransportError> {
        let endpoint = ApprovedEndpoint::new(self.kind, addr)?;
        ProviderTransport::new(endpoint, Secret::new(SECRET.into()).unwrap()).execute(
            self.adapter,
            prepared,
            &self.key,
            &self.validated,
            "run-1",
            cancel,
        )
    }
}

fn event(kind: &str, extra: serde_json::Value) -> String {
    let mut value = serde_json::json!({ "type": kind });
    value
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    format!("event: {kind}\ndata: {value}\n\n")
}

fn stream_with_text(host: &str, text: &str) -> String {
    if host == "openai-api" {
        event("response.created", serde_json::json!({}))
            + &event(
                "response.output_text.delta",
                serde_json::json!({"delta": text}),
            )
            + &event(
                "response.completed",
                serde_json::json!({"response":{"status":"completed","model":"native-api-model"}}),
            )
    } else {
        event(
            "message_start",
            serde_json::json!({"message":{"type":"message","role":"assistant","model":"native-api-model"}}),
        ) + &event(
            "content_block_delta",
            serde_json::json!({"delta":{"text": text}}),
        ) + &event("message_stop", serde_json::json!({}))
    }
}

fn head(status: &str, headers: &[String]) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {status}\r\n");
    for header in headers {
        out.push_str(header);
        out.push_str("\r\n");
    }
    out.push_str("\r\n");
    out.into_bytes()
}

fn sse_response(body: &[u8]) -> Vec<u8> {
    let mut out = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            format!("Content-Length: {}", body.len()),
        ],
    );
    out.extend_from_slice(body);
    out
}

fn read_request(stream: &mut TcpStream) -> Vec<u8> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let text = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
            let length = text
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .map(|v| v.trim().parse::<usize>().unwrap())
                .unwrap_or(0);
            if buf.len() >= end + 4 + length {
                return buf;
            }
        }
        let n = stream.read(&mut chunk).unwrap();
        assert!(n > 0, "client closed before the request was complete");
        buf.extend_from_slice(&chunk[..n]);
    }
}

/// Blocks until the client closes or 10 seconds pass, so the server never
/// ends the connection before the client acts.
fn hold(stream: &mut TcpStream) {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut byte = [0u8; 1];
    while stream.read(&mut byte).map(|n| n > 0).unwrap_or(false) {}
}

fn serve<F>(handler: F) -> (SocketAddr, JoinHandle<Vec<u8>>)
where
    F: FnOnce(&mut TcpStream) + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        let give_up = Instant::now() + Duration::from_secs(10);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(_) if Instant::now() < give_up => thread::sleep(Duration::from_millis(5)),
                Err(e) => panic!("no client connected: {e}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        let request = read_request(&mut stream);
        handler(&mut stream);
        request
    });
    (addr, handle)
}

fn respond(body: Vec<u8>) -> impl FnOnce(&mut TcpStream) + Send + 'static {
    move |s| {
        s.write_all(&body).unwrap();
    }
}

/// A listener nobody should reach.
fn silent() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    (listener, addr)
}

fn assert_no_connection(listener: &TcpListener) {
    thread::sleep(Duration::from_millis(50));
    assert!(
        matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock),
        "the transport connected although it must not"
    );
}

fn no_leak(error: &TransportError) {
    let printed = format!("{error} {error:?}");
    assert!(!printed.contains(SECRET), "secret in {printed}");
    assert!(!printed.contains("PRIVATE"), "body data in {printed}");
}

#[test]
fn nominal_stream_is_decoded_and_the_verified_body_is_sent() {
    for host in HOSTS {
        let s = setup(host);
        let body = stream_with_text(host, "PRIVATE_TEXT model=forged");
        let (addr, server) = serve(respond(sse_response(body.as_bytes())));
        let evidence = s.run(addr, &CancelToken::new()).unwrap();
        let request = server.join().unwrap();
        assert!(evidence.stream_complete && evidence.transport_success);
        assert_eq!(
            evidence.executed_models[0].model.as_str(),
            "native-api-model"
        );
        assert!(
            !serde_json::to_string(&evidence)
                .unwrap()
                .contains("PRIVATE_TEXT")
        );
        let text = String::from_utf8_lossy(&request).into_owned();
        let (path, credential) = if host == "openai-api" {
            (
                "POST /v1/responses HTTP/1.1\r\n",
                format!("Authorization: Bearer {SECRET}\r\n"),
            )
        } else {
            (
                "POST /v1/messages HTTP/1.1\r\n",
                format!("x-api-key: {SECRET}\r\n"),
            )
        };
        assert!(text.starts_with(path), "{text}");
        assert!(text.contains(&credential));
        assert!(text.contains("Connection: close\r\n"));
        assert!(request.ends_with(s.prepared.body.as_bytes()));
        assert!(!s.host.is_empty());
    }
}

/// Explicit output-token ceiling passed to `prepare`. It is not `max_output_bytes`.
const TOKEN_CEILING: u32 = 512;

const RICH_TASK: &str =
    "PRIVATE_RICH Résumé \"cité\" et C:\\temp\\x\n  ligne indentée\n日本語 🦀 fin";
const RICH_SKILL_BODY: &str = "Règle \"A\" \\ antislash\n  ligne indentée, 中文 ✓ 🦀";
// sha256 of RICH_SKILL_BODY, computed outside the code under test.
const RICH_SKILL_SHA: &str = "91dcae351559f5c6c51bc0543cf933ea52f510fa81af94b68a8b16b8e5d02bc0";
/// Hand-built oracle: task, then the selected instruction. Not derived from
/// `prepare` or `prepared_run`.
const RICH_PROMPT: &str = concat!(
    "PRIVATE_RICH Résumé \"cité\" et C:\\temp\\x\n  ligne indentée\n日本語 🦀 fin",
    "\n\nSelected instruction rich-instruction (sha256=",
    "91dcae351559f5c6c51bc0543cf933ea52f510fa81af94b68a8b16b8e5d02bc0",
    "):\n",
    "Règle \"A\" \\ antislash\n  ligne indentée, 中文 ✓ 🦀",
    "\n"
);

/// `max_output_bytes` for the semantic tests: unrelated to the token ceiling by
/// any simple ratio.
const RICH_MAX_OUTPUT_BYTES: usize = 6000;

/// (host, effort, literal wire value). Efforts shared by both protocols and
/// one specific to each, so a `prepare` that froze one value is detected.
fn effort_cases() -> Vec<(&'static str, EffortLevel, &'static str)> {
    vec![
        ("openai-api", EffortLevel::High, "high"),
        ("openai-api", EffortLevel::Xhigh, "xhigh"),
        ("openai-api", EffortLevel::Minimal, "minimal"),
        ("anthropic-api", EffortLevel::High, "high"),
        ("anthropic-api", EffortLevel::Xhigh, "xhigh"),
        ("anthropic-api", EffortLevel::Max, "max"),
    ]
}

fn rich_with(effort: EffortLevel) -> impl FnOnce(&mut ExecutionRequest) {
    move |request| {
        rich(request);
        request.effort = effort;
    }
}

fn rich(request: &mut ExecutionRequest) {
    request.prompt = RICH_TASK.into();
    request.skills = vec![ExecutionSkill {
        id: SkillId::parse("rich-instruction").unwrap(),
        content_sha256: RICH_SKILL_SHA.into(),
        kind: ExecutionSkillKind::Instruction,
        trust: SkillTrust::TrustedLocal,
        body: RICH_SKILL_BODY.into(),
    }];
}

struct Expected {
    model: String,
    effort: serde_json::Value,
    tokens: u32,
    prompt: &'static str,
}

fn expected(s: &Setup) -> Expected {
    let request = s.validated.request();
    Expected {
        model: request.model.as_str().into(),
        effort: serde_json::to_value(request.effort).unwrap(),
        tokens: TOKEN_CEILING,
        prompt: RICH_PROMPT,
    }
}

fn pointers(host: &str) -> [(&'static str, &'static str); 6] {
    // (field name, JSON pointer). `store` exists only for OpenAI and `role`
    // only for Anthropic.
    if host == "openai-api" {
        [
            ("model", "/model"),
            ("effort", "/reasoning/effort"),
            ("limit", "/max_output_tokens"),
            ("stream", "/stream"),
            ("store", "/store"),
            ("content", "/input"),
        ]
    } else {
        [
            ("model", "/model"),
            ("effort", "/output_config/effort"),
            ("limit", "/max_tokens"),
            ("stream", "/stream"),
            ("role", "/messages/0/role"),
            ("content", "/messages/0/content"),
        ]
    }
}

/// Checks the semantics of a received request and names the first faulty
/// field. `Ok` means every covered field matches.
fn check_received(host: &str, raw: &[u8], want: &Expected) -> Result<(), &'static str> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("framing")?;
    let value: serde_json::Value = serde_json::from_slice(&raw[split + 4..]).map_err(|_| "json")?;
    let object = value.as_object().ok_or("json")?;
    let openai = host == "openai-api";
    let keys: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let allowed: BTreeSet<&str> = if openai {
        BTreeSet::from([
            "model",
            "input",
            "reasoning",
            "max_output_tokens",
            "stream",
            "store",
        ])
    } else {
        BTreeSet::from(["model", "messages", "output_config", "max_tokens", "stream"])
    };
    if keys != allowed {
        return Err("keys");
    }
    let field = |name: &str| -> &serde_json::Value {
        let pointer = pointers(host).iter().find(|(n, _)| *n == name).unwrap().1;
        value.pointer(pointer).unwrap_or(&serde_json::Value::Null)
    };
    if field("model") != &serde_json::json!(want.model) {
        return Err("model");
    }
    if field("effort") != &want.effort {
        return Err("effort");
    }
    // The container of the effort must hold nothing else.
    let container = if openai { "reasoning" } else { "output_config" };
    if value[container].as_object().map(|o| o.len()) != Some(1) {
        return Err("effort");
    }
    if field("limit") != &serde_json::json!(want.tokens) {
        return Err("limit");
    }
    if field("stream") != &serde_json::json!(true) {
        return Err("stream");
    }
    if openai {
        if field("store") != &serde_json::json!(false) {
            return Err("store");
        }
    } else {
        let messages = value["messages"].as_array().ok_or("role")?;
        if messages.len() != 1 || messages[0].as_object().map(|o| o.len()) != Some(2) {
            return Err("role");
        }
        if field("role") != &serde_json::json!("user") {
            return Err("role");
        }
    }
    if field("content") != &serde_json::json!(want.prompt) {
        return Err("content");
    }
    Ok(())
}

fn receive(s: &Setup, host: &str) -> Vec<u8> {
    let (addr, server) = serve(respond(sse_response(
        stream_with_text(host, "ok").as_bytes(),
    )));
    s.run(addr, &CancelToken::new()).unwrap();
    server.join().unwrap()
}

#[test]
fn the_received_request_carries_the_authorized_semantics() {
    for (host, effort, literal) in effort_cases() {
        let s = setup_tweaked(host, 5_000, RICH_MAX_OUTPUT_BYTES, rich_with(effort));
        let raw = receive(&s, host);
        assert!(raw.ends_with(s.prepared.body.as_bytes()));
        assert_eq!(
            check_received(host, &raw, &expected(&s)),
            Ok(()),
            "{host} {literal}"
        );
        // Independent literals for the fixture values, not read back from it.
        let want = expected(&s);
        assert_eq!(want.model, "exact-test-model");
        assert_eq!(want.effort, serde_json::json!(literal));
        assert_eq!(want.tokens, 512);
        assert_eq!(
            s.validated.request().max_output_bytes,
            RICH_MAX_OUTPUT_BYTES
        );
    }
}

#[test]
fn the_received_request_verifier_names_each_corrupted_field() {
    for (host, effort, literal) in effort_cases() {
        let s = setup_tweaked(host, 5_000, RICH_MAX_OUTPUT_BYTES, rich_with(effort));
        let raw = receive(&s, host);
        let want = expected(&s);
        assert_eq!(check_received(host, &raw, &want), Ok(()));
        let split = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let valid: serde_json::Value = serde_json::from_slice(&raw[split..]).unwrap();
        let swapped = format!(
            "{}{}",
            RICH_PROMPT[RICH_PROMPT.find("\n\nSelected").unwrap()..].trim_start(),
            &RICH_PROMPT[..RICH_PROMPT.find("\n\nSelected").unwrap()]
        );
        let ptr = |name: &str| pointers(host).iter().find(|(n, _)| *n == name).unwrap().1;
        let mut cases: Vec<(&str, &str, serde_json::Value)> = vec![
            ("model", "model", serde_json::json!("other-model")),
            ("effort", "effort", serde_json::json!("low")),
            ("limit", "limit", serde_json::json!(513)),
            ("stream", "stream", serde_json::json!(false)),
            (
                "truncated content",
                "content",
                serde_json::json!(&RICH_PROMPT[..RICH_PROMPT.len() - 1]),
            ),
            (
                "duplicated content",
                "content",
                serde_json::json!(format!("{RICH_PROMPT}{RICH_PROMPT}")),
            ),
            ("inverted content", "content", serde_json::json!(swapped)),
            ("instruction lost", "content", serde_json::json!(RICH_TASK)),
        ];
        if host == "openai-api" {
            cases.push(("store", "store", serde_json::json!(true)));
        } else {
            cases.push(("role", "role", serde_json::json!("assistant")));
        }
        for (label, field, replacement) in cases {
            let mut mutated = valid.clone();
            *mutated.pointer_mut(ptr(field)).unwrap() = replacement;
            let mut bytes = raw[..split].to_vec();
            bytes.extend(serde_json::to_vec(&mutated).unwrap());
            assert_eq!(
                check_received(host, &bytes, &want),
                Err(field),
                "{host} {literal}: {label}"
            );
        }
        // An unexpected extra key, and a dropped one.
        let mut extra = valid.clone();
        extra["temperature"] = serde_json::json!(0);
        let mut bytes = raw[..split].to_vec();
        bytes.extend(serde_json::to_vec(&extra).unwrap());
        assert_eq!(check_received(host, &bytes, &want), Err("keys"), "{host}");
        let mut dropped = valid.clone();
        dropped.as_object_mut().unwrap().remove("stream");
        let mut bytes = raw[..split].to_vec();
        bytes.extend(serde_json::to_vec(&dropped).unwrap());
        assert_eq!(check_received(host, &bytes, &want), Err("keys"), "{host}");
        // An extra key inside the effort container.
        let mut nested = valid.clone();
        let container = if host == "openai-api" {
            "reasoning"
        } else {
            "output_config"
        };
        nested[container]["summary"] = serde_json::json!("auto");
        let mut bytes = raw[..split].to_vec();
        bytes.extend(serde_json::to_vec(&nested).unwrap());
        assert_eq!(check_received(host, &bytes, &want), Err("effort"), "{host}");
    }
}

#[test]
fn unsupported_request_surfaces_are_refused_before_a_body_exists() {
    let authority = EnvelopeAuthority::from_seed(&[7; 32]);
    type Tweak = fn(&mut ExecutionRequest);
    let cases: [(&str, Tweak); 3] = [
        ("tools host policy", |r| r.tools = ToolSelection::HostPolicy),
        ("tools allow list", |r| {
            r.tools = ToolSelection::AllowList(vec!["read".into()])
        }),
        ("named agent", |r| r.agent = Some("reviewer".into())),
    ];
    for host in HOSTS {
        let adapter: &dyn ProviderAdapter = if host == "openai-api" {
            &OpenAiResponsesAdapter
        } else {
            &AnthropicMessagesAdapter
        };
        for (label, tweak) in cases {
            let validated = validated_with(host, 5_000, 8192, tweak);
            assert!(
                matches!(
                    adapter.prepare(&validated, &authority, "run-1", TOKEN_CEILING),
                    Err(BridgeError::Unsupported)
                ),
                "{host}: {label}"
            );
        }
    }
}

#[test]
fn chunked_stream_is_decoded_and_a_cut_chunk_is_truncated() {
    let s = setup("openai-api");
    let body = stream_with_text("openai-api", "hello");
    let (a, b) = body.as_bytes().split_at(40);
    let mut wire = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            "Transfer-Encoding: chunked".into(),
        ],
    );
    for part in [a, b] {
        wire.extend_from_slice(format!("{:x}\r\n", part.len()).as_bytes());
        wire.extend_from_slice(part);
        wire.extend_from_slice(b"\r\n");
    }
    wire.extend_from_slice(b"0\r\n\r\n");
    let (addr, server) = serve(respond(wire.clone()));
    assert!(s.run(addr, &CancelToken::new()).unwrap().stream_complete);
    server.join().unwrap();

    wire.truncate(wire.len() - 30);
    let (addr, server) = serve(respond(wire));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Truncated)
    );
    server.join().unwrap();
}

#[test]
fn http_errors_are_normalized_without_response_data() {
    let cases: Vec<(&str, Vec<String>, TransportError)> = vec![
        ("401 Unauthorized", vec![], TransportError::Unauthorized),
        ("403 Forbidden", vec![], TransportError::Unauthorized),
        (
            "429 Too Many Requests",
            vec!["Retry-After: 7".into()],
            TransportError::RateLimited {
                retry_after_secs: Some(7),
            },
        ),
        (
            "429 Too Many Requests",
            vec![],
            TransportError::RateLimited {
                retry_after_secs: None,
            },
        ),
        (
            "429 Too Many Requests",
            vec!["Retry-After: soon".into()],
            TransportError::RateLimited {
                retry_after_secs: None,
            },
        ),
        (
            "429 Too Many Requests",
            vec!["Retry-After: Wed, 21 Oct 2015 07:28:00 GMT".into()],
            TransportError::RateLimited {
                retry_after_secs: None,
            },
        ),
        (
            "429 Too Many Requests",
            vec!["Retry-After: -5".into()],
            TransportError::RateLimited {
                retry_after_secs: None,
            },
        ),
        (
            "429 Too Many Requests",
            vec!["Retry-After: 99999999999999999999999".into()],
            TransportError::RateLimited {
                retry_after_secs: Some(3600),
            },
        ),
        (
            "429 Too Many Requests",
            vec!["Retry-After: 5".into(), "Retry-After: 6".into()],
            TransportError::RateLimited {
                retry_after_secs: None,
            },
        ),
        (
            "500 Internal Server Error",
            vec![],
            TransportError::ServerError { status: 500 },
        ),
        (
            "503 Service Unavailable",
            vec![],
            TransportError::ServerError { status: 503 },
        ),
        (
            "404 Not Found",
            vec![],
            TransportError::Rejected { status: 404 },
        ),
        ("302 Found", vec![], TransportError::Malformed),
    ];
    for host in HOSTS {
        let s = setup(host);
        for (status, mut headers, expected) in cases.clone() {
            let echo = format!("PRIVATE echo {SECRET}");
            headers.push(format!("Content-Length: {}", echo.len()));
            let mut wire = head(status, &headers);
            wire.extend_from_slice(echo.as_bytes());
            let (addr, server) = serve(respond(wire));
            let got = s.run(addr, &CancelToken::new());
            server.join().unwrap();
            assert_eq!(got.as_ref().err(), Some(&expected), "{status} {headers:?}");
            no_leak(&expected);
        }
    }
}

#[test]
fn a_body_shorter_than_content_length_is_truncated() {
    let s = setup("openai-api");
    let body = stream_with_text("openai-api", "x");
    let mut wire = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            format!("Content-Length: {}", body.len() + 100),
        ],
    );
    wire.extend_from_slice(body.as_bytes());
    let (addr, server) = serve(respond(wire));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Truncated)
    );
    server.join().unwrap();
}

#[test]
fn a_stream_cut_without_a_terminal_event_is_truncated() {
    for host in HOSTS {
        let s = setup(host);
        let full = stream_with_text(host, "x");
        // Complete frames but no terminal event.
        let last = full.trim_end().rfind("\n\n").unwrap() + 2;
        let no_terminal = full[..last].to_string();
        // Cut in the middle of the last frame.
        let mid = full[..full.len() - 10].to_string();
        for body in [no_terminal, mid, String::new()] {
            let (addr, server) = serve(respond(sse_response(body.as_bytes())));
            assert_eq!(
                s.run(addr, &CancelToken::new()),
                Err(TransportError::Truncated),
                "{body:?}"
            );
            server.join().unwrap();
        }
    }
}

#[test]
fn forged_or_malformed_events_and_heads_are_malformed() {
    let s = setup("openai-api");
    let bodies = [
        // Declared type differs from the JSON type.
        "event: response.created\ndata: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\"}}\n\n".to_string(),
        // Not JSON.
        "data: {not json\n\n".to_string(),
        // Unknown SSE field.
        "forged: 1\n\n".to_string(),
        // Duplicate event line.
        "event: a\nevent: b\ndata: {\"type\":\"a\"}\n\n".to_string(),
    ];
    for body in bodies {
        let (addr, server) = serve(respond(sse_response(body.as_bytes())));
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::Malformed),
            "{body}"
        );
        server.join().unwrap();
    }
    let ok = stream_with_text("openai-api", "x");
    let heads: Vec<Vec<String>> = vec![
        vec![format!("Content-Length: {}", ok.len())],
        vec![
            "Content-Type: application/json".into(),
            format!("Content-Length: {}", ok.len()),
        ],
        vec![
            "Content-Type: text/event-stream".into(),
            "Content-Encoding: gzip".into(),
            format!("Content-Length: {}", ok.len()),
        ],
        vec![
            "Content-Type: text/event-stream".into(),
            "Transfer-Encoding: chunked".into(),
            format!("Content-Length: {}", ok.len()),
        ],
        vec![
            "Content-Type: text/event-stream".into(),
            format!("Content-Length: {}", ok.len()),
            format!("Content-Length: {}", ok.len()),
        ],
    ];
    for headers in heads {
        let mut wire = head("200 OK", &headers);
        wire.extend_from_slice(ok.as_bytes());
        let (addr, server) = serve(respond(wire));
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::Malformed),
            "{headers:?}"
        );
        server.join().unwrap();
    }
    // Both framings announced over a body that is valid chunked data: only the
    // conflict makes it malformed.
    let mut wire = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            "Transfer-Encoding: chunked".into(),
            format!("Content-Length: {}", ok.len() + 12),
        ],
    );
    wire.extend_from_slice(format!("{:x}\r\n{ok}\r\n0\r\n\r\n", ok.len()).as_bytes());
    let (addr, server) = serve(respond(wire));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Malformed)
    );
    server.join().unwrap();
    let (addr, server) = serve(respond(b"garbage\r\n\r\n".to_vec()));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Malformed)
    );
    server.join().unwrap();
}

#[test]
fn oversized_responses_and_headers_hit_the_limits() {
    let s = setup_with("openai-api", 5_000, 1024);
    let big = "x".repeat(4096);
    // Declared length above the limit: refused before the body is read.
    let (addr, server) = serve(respond(head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            format!("Content-Length: {}", big.len()),
        ],
    )));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    // No length, body streams past the limit until close.
    let mut wire = head("200 OK", &["Content-Type: text/event-stream".into()]);
    wire.extend_from_slice(big.as_bytes());
    let (addr, server) = serve(respond(wire));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    // Chunked body past the limit.
    let mut wire = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            "Transfer-Encoding: chunked".into(),
        ],
    );
    wire.extend_from_slice(format!("{:x}\r\n{big}\r\n0\r\n\r\n", big.len()).as_bytes());
    let (addr, server) = serve(respond(wire));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    // Headers above 16 KiB, and a head that never ends.
    let mut wire = head("200 OK", &[format!("X-Pad: {}", "a".repeat(20 * 1024))]);
    wire.extend_from_slice(b"body");
    let (addr, server) = serve(respond(wire));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    let (addr, server) = serve(|s| {
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\n");
        let _ = s.write_all(&vec![b'a'; 20 * 1024]);
    });
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    // A head whose terminator arrives after 16 KiB.
    let mut wire = head("200 OK", &[format!("X-Pad: {}", "a".repeat(17_000))]);
    wire.extend_from_slice(b"body");
    let (addr, server) = serve(respond(wire));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
    // Endless bodies must stop at the limit, not at the deadline.
    for chunked in [false, true] {
        let s = setup_with("openai-api", 20_000, 1024);
        let (addr, server) = serve(move |st| {
            let framing = if chunked {
                "Transfer-Encoding: chunked"
            } else {
                "Connection: close"
            };
            let _ = st.write_all(&head(
                "200 OK",
                &["Content-Type: text/event-stream".into(), framing.into()],
            ));
            let piece = "x".repeat(256);
            for _ in 0..200 {
                let out = if chunked {
                    format!("100\r\n{piece}\r\n")
                } else {
                    piece.clone()
                };
                if st.write_all(out.as_bytes()).is_err() {
                    return;
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
        let started = Instant::now();
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::Limit),
            "chunked={chunked}"
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        server.join().unwrap();
    }
    // Too many events for the decoder bound, inside the byte limit.
    let s = setup_with("openai-api", 5_000, 4 * 1024 * 1024);
    let flood = "data: {\"type\":\"x\"}\n\n".repeat(MAX_TRANSPORT_EVENTS + 1);
    let (addr, server) = serve(respond(sse_response(flood.as_bytes())));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
}

#[test]
fn a_server_that_never_answers_times_out() {
    let s = setup_with("openai-api", 300, 8192);
    let (addr, server) = serve(hold);
    let started = Instant::now();
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Timeout)
    );
    assert!(started.elapsed() < Duration::from_secs(3));
    server.join().unwrap();
}

#[test]
fn a_stalled_stream_times_out_and_cancellation_stops_a_read() {
    let s = setup_with("openai-api", 300, 8192);
    let (addr, server) = serve(|st| {
        st.write_all(&head(
            "200 OK",
            &[
                "Content-Type: text/event-stream".into(),
                "Content-Length: 5000".into(),
            ],
        ))
        .unwrap();
        hold(st);
    });
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Timeout)
    );
    server.join().unwrap();

    let s = setup_with("openai-api", 30_000, 8192);
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let (addr, server) = serve(move |st| {
        st.write_all(&head(
            "200 OK",
            &[
                "Content-Type: text/event-stream".into(),
                "Content-Length: 5000".into(),
            ],
        ))
        .unwrap();
        st.write_all(b"data: {\"type\":\"response.created\"}\n\n")
            .unwrap();
        tx.send(()).unwrap();
        hold(st);
    });
    let cancel = CancelToken::new();
    let trigger = cancel.clone();
    let canceller = thread::spawn(move || {
        rx.recv().unwrap();
        thread::sleep(Duration::from_millis(50));
        trigger.cancel();
    });
    let started = Instant::now();
    assert_eq!(s.run(addr, &cancel), Err(TransportError::Cancelled));
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "cancel was not prompt"
    );
    canceller.join().unwrap();
    server.join().unwrap();
}

#[test]
fn a_cancelled_token_prevents_any_connection() {
    let s = setup("openai-api");
    let (listener, addr) = silent();
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(s.run(addr, &cancel), Err(TransportError::Cancelled));
    assert_no_connection(&listener);
}

#[test]
fn only_loopback_ip_endpoints_with_a_port_are_approved() {
    let kind = SupplementalBridgeKind::OpenAiCompatibleApi;
    for text in [
        "192.0.2.1:443",
        "8.8.8.8:80",
        "0.0.0.0:80",
        "[::]:80",
        "[2001:db8::1]:80",
        "[::ffff:127.0.0.1]:80",
        "127.0.0.1:0",
        "[::1]:0",
        "localhost:80",
        "example.com:80",
        "127.0.0.1",
        "",
    ] {
        assert_eq!(
            ApprovedEndpoint::parse(kind, text),
            Err(TransportError::Refused),
            "{text}"
        );
    }
    assert!(ApprovedEndpoint::parse(kind, "127.0.0.1:8080").is_ok());
    assert!(ApprovedEndpoint::parse(kind, "127.0.0.2:8080").is_ok());
    assert!(ApprovedEndpoint::parse(kind, "[::1]:8080").is_ok());
}

#[test]
fn an_endpoint_approved_for_another_provider_is_refused_without_connecting() {
    let s = setup("openai-api");
    let (listener, addr) = silent();
    let other =
        ApprovedEndpoint::new(SupplementalBridgeKind::AnthropicCompatibleApi, addr).unwrap();
    let transport = ProviderTransport::new(other, Secret::new(SECRET.into()).unwrap());
    let got = transport.execute(
        s.adapter,
        &s.prepared,
        &s.key,
        &s.validated,
        "run-1",
        &CancelToken::new(),
    );
    assert_eq!(got, Err(TransportError::Refused));
    // An adapter for the other provider than the signed envelope is refused too.
    let wrong = ProviderTransport::new(
        ApprovedEndpoint::new(SupplementalBridgeKind::OpenAiCompatibleApi, addr).unwrap(),
        Secret::new(SECRET.into()).unwrap(),
    );
    let got = wrong.execute(
        &AnthropicMessagesAdapter,
        &s.prepared,
        &s.key,
        &s.validated,
        "run-1",
        &CancelToken::new(),
    );
    assert_eq!(got, Err(TransportError::Envelope));
    assert_no_connection(&listener);
}

#[test]
fn an_envelope_changed_after_signing_is_refused_before_any_connection() {
    for host in HOSTS {
        let s = setup(host);
        let (listener, addr) = silent();
        let mut body = s.prepared.clone();
        body.body = PreparedInput::new(b"{\"model\":\"other\"}".to_vec());
        let mut path = s.prepared.clone();
        path.path = "/injected".into();
        let mut crlf_path = s.prepared.clone();
        crlf_path.path = format!("{}\r\nX-Injected: 1", s.prepared.path);
        let mut crlf_method = s.prepared.clone();
        crlf_method.method = "POST\r\nX-Injected: 1".into();
        let mut header = s.prepared.clone();
        header.static_headers.insert("x-extra".into(), "1".into());
        let mut credential_name = s.prepared.clone();
        credential_name.credential_header_name = "x-forward".into();
        let mut mode = s.prepared.clone();
        mode.signed_route.envelope.mode = ExecutionMode::Execute;
        let mut signature = s.prepared.clone();
        signature.signed_route.signature_hex = "00".repeat(64);
        let mut timeout = s.prepared.clone();
        timeout.timeout_ms += 1;
        for tampered in [
            body,
            path,
            crlf_path,
            crlf_method,
            header,
            credential_name,
            mode,
            signature,
            timeout,
        ] {
            assert_eq!(
                s.run_prepared(&tampered, addr, &CancelToken::new()),
                Err(TransportError::Envelope)
            );
        }
        // Wrong trust key.
        let endpoint = ApprovedEndpoint::new(s.kind, addr).unwrap();
        let transport = ProviderTransport::new(endpoint, Secret::new(SECRET.into()).unwrap());
        assert_eq!(
            transport.execute(
                s.adapter,
                &s.prepared,
                &[9; 32],
                &s.validated,
                "run-1",
                &CancelToken::new()
            ),
            Err(TransportError::Envelope)
        );
        // Wrong run id.
        assert_eq!(
            transport.execute(
                s.adapter,
                &s.prepared,
                &s.key,
                &s.validated,
                "run-2",
                &CancelToken::new()
            ),
            Err(TransportError::Envelope)
        );
        assert_no_connection(&listener);
    }
}

fn b64(bytes: &[u8], alphabet: &[u8; 64]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(alphabet[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
const STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn pct(value: &str, all: bool) -> String {
    value
        .bytes()
        .map(|b| {
            if !all && (b.is_ascii_alphanumeric() || b"-_.~".contains(&b)) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn join(parts: impl Iterator<Item = String>) -> String {
    let mut out = String::new();
    for part in parts {
        out.push_str(&part);
    }
    out
}

fn mixed_case(text: &str) -> String {
    text.chars()
        .enumerate()
        .map(|(i, c)| {
            if i % 2 == 0 {
                c.to_ascii_uppercase()
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect()
}

fn wrap(text: &str, width: usize) -> String {
    text.as_bytes()
        .chunks(width)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

fn json_escaped(text: &str) -> String {
    let quoted = serde_json::to_string(text).unwrap();
    quoted[1..quoted.len() - 1].to_owned()
}

fn secret_streams() -> Vec<(&'static str, Vec<u8>)> {
    let with_text = |text: &str| stream_with_text("openai-api", text).into_bytes();
    let escaped = join(SECRET.chars().map(|c| format!("\\u{:04x}", c as u32)));
    let raw_json = |body: &str| body.replace("HERE", &escaped).into_bytes();
    let hex = join(SECRET.bytes().map(|b| format!("{b:02x}")));
    let mut cases = vec![
        ("raw", with_text(SECRET)),
        (
            "raw inside a longer word",
            with_text(&format!("prefix{SECRET}suffix")),
        ),
        (
            "json escaped by hand",
            raw_json(
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"HERE\"}\n\ndata: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\"}}\n\n",
            ),
        ),
        (
            "comment line",
            format!(": {SECRET}\n\n{}", stream_with_text("openai-api", "x")).into_bytes(),
        ),
        ("base64 standard", with_text(&b64(SECRET.as_bytes(), STD))),
        ("base64 url-safe", with_text(&b64(SECRET.as_bytes(), URL))),
        ("percent unreserved kept", with_text(&pct(SECRET, false))),
        ("percent everything", with_text(&pct(SECRET, true))),
        ("hex", with_text(&hex)),
        ("hex upper case", with_text(&hex.to_uppercase())),
        ("hex mixed case", with_text(&mixed_case(&hex))),
        (
            "percent lower case",
            with_text(&pct(SECRET, true).to_lowercase()),
        ),
        (
            "percent mixed case",
            with_text(&mixed_case(&pct(SECRET, true))),
        ),
        ("secret in another case", with_text(&SECRET.to_uppercase())),
        (
            "base64 wrapped by MIME line breaks",
            with_text(&wrap(&b64(SECRET.as_bytes(), STD), 6)),
        ),
        ("cut by a line break between data lines", {
            let escaped = json_escaped(SECRET);
            let (a, b) = escaped.split_at(5);
            format!(
                    "event: response.output_text.delta\ndata: {{\"type\":\"response.output_text.delta\",\"delta\":\"{a}\ndata: {b}\"}}\n\n{}",
                    stream_with_text("openai-api", "x")
                )
                .into_bytes()
        }),
    ];
    for shift in 1..=2usize {
        let mut prefixed = vec![b'Q'; shift];
        prefixed.extend_from_slice(SECRET.as_bytes());
        // A copy that sits at another alignment inside a bigger base64 text.
        let text = b64(&prefixed, STD);
        cases.push((
            if shift == 1 {
                "base64 at offset 1"
            } else {
                "base64 at offset 2"
            },
            with_text(&text),
        ));
    }
    // Split between two SSE events on the same JSON path.
    let (a, b) = SECRET.split_at(7);
    let split = event("response.created", serde_json::json!({}))
        + &event(
            "response.output_text.delta",
            serde_json::json!({"delta": a}),
        )
        + &event(
            "response.output_text.delta",
            serde_json::json!({"delta": b}),
        )
        + &event(
            "response.completed",
            serde_json::json!({"response":{"status":"completed","model":"native-api-model"}}),
        );
    cases.push(("split between two events", split.into_bytes()));
    cases
}

#[test]
fn a_response_that_carries_the_secret_in_any_covered_form_is_refused() {
    let s = setup("openai-api");
    for (name, body) in secret_streams() {
        let (addr, server) = serve(respond(sse_response(&body)));
        let got = s.run(addr, &CancelToken::new());
        server.join().unwrap();
        assert_eq!(got, Err(TransportError::SecretEcho), "{name}");
        no_leak(&got.unwrap_err());
    }
}

#[test]
fn a_secret_split_between_two_tcp_chunks_is_still_refused() {
    let s = setup("openai-api");
    let body = format!(": {SECRET}\n\n{}", stream_with_text("openai-api", "x"));
    let wire = sse_response(body.as_bytes());
    let cut = head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            format!("Content-Length: {}", body.len()),
        ],
    )
    .len()
        + 2
        + 6;
    let (addr, server) = serve(move |st| {
        st.set_nodelay(true).unwrap();
        st.write_all(&wire[..cut]).unwrap();
        st.flush().unwrap();
        thread::sleep(Duration::from_millis(80));
        st.write_all(&wire[cut..]).unwrap();
    });
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::SecretEcho)
    );
    server.join().unwrap();
}

#[test]
fn a_response_without_the_secret_is_accepted_as_a_control() {
    // Same shapes as the refusal cases, minus the secret: the refusals above
    // come from the secret and not from the shape.
    let s = setup("openai-api");
    for text in ["x", "prefix-suffix", "c2stdGVzdA==", "%73%6B", "736b"] {
        let body = stream_with_text("openai-api", text);
        let (addr, server) = serve(respond(sse_response(body.as_bytes())));
        assert!(s.run(addr, &CancelToken::new()).is_ok(), "{text}");
        server.join().unwrap();
    }
}

#[test]
fn credentials_that_are_too_short_or_not_header_safe_are_refused() {
    for bad in [
        "",
        "short",
        "1234567",
        "has space in it",
        "new\nline-secret",
        "clé-secrète-long",
    ] {
        assert!(
            matches!(Secret::new(bad.into()), Err(TransportError::Credential)),
            "{bad:?}"
        );
    }
    assert!(Secret::new("12345678".into()).is_ok());
    assert!(matches!(
        Redactor::new(&["short"]),
        Err(TransportError::Credential)
    ));
}

#[test]
fn the_redactor_covers_non_ascii_values_and_json_escapes() {
    let value = "clé-secrète-日本語-№1-🔑";
    let redactor = Redactor::new(&[value]).unwrap();
    let python = "cl\\u00e9-secr\\u00e8te-\\u65e5\\u672c\\u8a9e-\\u21161-\\ud83d\\udd11";
    let upper = "cl\\u00E9-secr\\u00E8te-\\u65E5\\u672C\\u8A9E-\\u21161-\\uD83D\\uDD11";
    let full = join(value.encode_utf16().map(|u| format!("\\u{u:04x}")));
    let serde = serde_json::to_string(value).unwrap();
    for form in [
        value.to_string(),
        python.into(),
        upper.into(),
        full,
        serde,
        pct(value, false),
        pct(value, true),
        b64(value.as_bytes(), STD),
        b64(value.as_bytes(), URL),
    ] {
        assert!(redactor.leaks(form.as_bytes()), "{form}");
    }
    let hex = join(value.bytes().map(|b| format!("{b:02x}")));
    let pct_lower = pct(value, true).to_lowercase();
    for form in [
        hex.to_uppercase(),
        mixed_case(&hex),
        pct_lower.clone(),
        mixed_case(&pct_lower),
        pct(value, false).to_lowercase(),
        value.to_ascii_uppercase(),
        wrap(&b64(value.as_bytes(), STD), 5),
    ] {
        assert!(redactor.leaks(form.as_bytes()), "{form}");
    }
    // Case folding is ASCII only: a non-ASCII case variant is not covered.
    assert!(!redactor.leaks(value.to_uppercase().as_bytes()));
    // The escaped solidus is decoded before comparison, and asserted here.
    let slashed = Redactor::new(&["ab/cd-secret/value"]).unwrap();
    assert!(slashed.leaks_in_sse(b"data: {\"type\":\"t\",\"a\":\"ab\\/cd-secret\\/value\"}\n\n"));
    assert!(!slashed.leaks(b"ab-cd-secret-value"));
    // Any JSON escaping of the value is decoded before comparison, including
    // a mix of escaped and plain characters.
    let mixed =
        "data: {\"type\":\"t\",\"a\":\"cl\\u00e9-secr\\u00e8te-日本語-\\u2116\\u0031-🔑\"}\n\n";
    assert!(redactor.leaks_in_sse(mixed.as_bytes()));
    assert!(!redactor.leaks_in_sse(b"data: {\"type\":\"t\",\"a\":\"nothing here\"}\n\n"));
    assert!(!redactor.leaks(b"unrelated text of some length"));
}

#[test]
fn debug_output_never_shows_the_credential() {
    let secret = Secret::new(SECRET.into()).unwrap();
    let endpoint =
        ApprovedEndpoint::parse(SupplementalBridgeKind::OpenAiCompatibleApi, "127.0.0.1:9")
            .unwrap();
    let transport = ProviderTransport::new(endpoint, secret);
    let printed = format!("{transport:?} {:?}", Redactor::new(&[SECRET]).unwrap());
    assert!(!printed.contains("sk-te"));
    assert!(printed.contains("REDACTED"));
}

#[test]
fn ipv6_loopback_is_usable_when_the_host_allows_binding_it() {
    let Ok(listener) = TcpListener::bind("[::1]:0") else {
        eprintln!("SKIPPED: this host cannot bind [::1]");
        return;
    };
    let addr = listener.local_addr().unwrap();
    let s = setup("openai-api");
    let body = stream_with_text("openai-api", "x");
    let server = thread::spawn(move || {
        let (mut st, _) = listener.accept().unwrap();
        let request = read_request(&mut st);
        st.write_all(&sse_response(body.as_bytes())).unwrap();
        request
    });
    assert!(s.run(addr, &CancelToken::new()).unwrap().stream_complete);
    assert!(String::from_utf8_lossy(&server.join().unwrap()).contains("Host: [::1]:"));
}

/// How a saturation attempt ended.
enum Backlog {
    Full(TcpListener, SocketAddr, Vec<TcpStream>),
    /// The host did not saturate, with the reason.
    Unavailable(String),
}

/// Fills the accept backlog of a loopback listener nobody accepts from. Only a
/// connect timeout counts as saturation, and a second probe must time out too.
/// std offers no way to set the listen backlog and this crate has no direct
/// libc or socket2 dependency, so the kernel default decides.
fn full_backlog() -> Backlog {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let mut held = Vec::new();
    let is_timeout = |e: &std::io::Error| {
        matches!(
            e.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
        )
    };
    for _ in 0..1024 {
        match TcpStream::connect_timeout(&addr, Duration::from_millis(150)) {
            Ok(stream) => held.push(stream),
            Err(e) if is_timeout(&e) => {
                return match TcpStream::connect_timeout(&addr, Duration::from_millis(150)) {
                    Err(probe) if is_timeout(&probe) => Backlog::Full(listener, addr, held),
                    other => Backlog::Unavailable(format!(
                        "the probe after the first timeout did not time out: {:?}",
                        other.map(|_| "connected")
                    )),
                };
            }
            Err(e) => {
                return Backlog::Unavailable(format!(
                    "connect failed with {:?} after {} connections",
                    e.kind(),
                    held.len()
                ));
            }
        }
    }
    Backlog::Unavailable(format!(
        "{} connections did not fill the backlog",
        held.len()
    ))
}

#[test]
fn cancellation_and_the_deadline_interrupt_a_connection_that_cannot_complete() {
    let (_listener, addr, _held) = match full_backlog() {
        Backlog::Full(listener, addr, held) => (listener, addr, held),
        Backlog::Unavailable(reason) => {
            // Explicit skip: this host cannot build the condition, so the
            // connect guard is untested here. Not a pass.
            eprintln!("SKIPPED connect cancellation test: {reason}");
            return;
        }
    };
    let s = setup_with("openai-api", 30_000, 8192);
    let cancel = CancelToken::new();
    let trigger = cancel.clone();
    let canceller = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        trigger.cancel();
    });
    let started = Instant::now();
    assert_eq!(s.run(addr, &cancel), Err(TransportError::Cancelled));
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "connect ignored the token"
    );
    canceller.join().unwrap();
    let s = setup_with("openai-api", 400, 8192);
    let started = Instant::now();
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Timeout)
    );
    assert!(started.elapsed() < Duration::from_secs(3));
}

fn chunked_head() -> Vec<u8> {
    head(
        "200 OK",
        &[
            "Content-Type: text/event-stream".into(),
            "Transfer-Encoding: chunked".into(),
        ],
    )
}

#[test]
fn chunked_framing_defects_are_refused() {
    let s = setup("openai-api");
    let ok = stream_with_text("openai-api", "x");
    let good = |tail: &str| format!("{:x}\r\n{ok}\r\n{tail}", ok.len());
    let cases: Vec<(&str, String, TransportError)> = vec![
        (
            "chunk extension",
            format!("{:x};ext=1\r\n{ok}\r\n0\r\n\r\n", ok.len()),
            TransportError::Malformed,
        ),
        (
            "trailer",
            good("0\r\nX-Trailer: 1\r\n\r\n"),
            TransportError::Malformed,
        ),
        (
            "non-hex size",
            format!("zz\r\n{ok}\r\n0\r\n\r\n"),
            TransportError::Malformed,
        ),
        (
            "signed size",
            "+5\r\nhello\r\n0\r\n\r\n".to_string(),
            TransportError::Malformed,
        ),
        (
            "space before size",
            " 5\r\nhello\r\n0\r\n\r\n".to_string(),
            TransportError::Malformed,
        ),
        (
            "empty size line",
            format!("\r\n{ok}\r\n0\r\n\r\n"),
            TransportError::Malformed,
        ),
        (
            "nine digit size",
            "000000005\r\nhello\r\n0\r\n\r\n".into(),
            TransportError::Malformed,
        ),
        (
            "sixteen digit size",
            "ffffffffffffffff\r\n".into(),
            TransportError::Malformed,
        ),
        (
            "eight digit huge size",
            "ffffffff\r\n".into(),
            TransportError::Limit,
        ),
        (
            "missing CRLF after data",
            format!("{:x}\r\n{ok}XX0\r\n\r\n", ok.len()),
            TransportError::Malformed,
        ),
        (
            "bytes after the last chunk",
            good("0\r\n\r\nextra"),
            TransportError::Malformed,
        ),
    ];
    // A size line that never ends must be refused as soon as it is too long,
    // not at the deadline.
    let mut wire = chunked_head();
    wire.extend_from_slice("a".repeat(40).as_bytes());
    let (addr, server) = serve(move |st| {
        let _ = st.write_all(&wire);
        hold(st);
    });
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Malformed),
        "endless size line"
    );
    server.join().unwrap();
    for (name, body, expected) in cases {
        let mut wire = chunked_head();
        wire.extend_from_slice(body.as_bytes());
        let (addr, server) = serve(move |st| {
            let _ = st.write_all(&wire);
        });
        assert_eq!(s.run(addr, &CancelToken::new()), Err(expected), "{name}");
        server.join().unwrap();
    }
}

#[test]
fn unexpected_statuses_and_http_1_0_are_handled_explicitly() {
    let s = setup("openai-api");
    let ok = stream_with_text("openai-api", "x");
    // HTTP/1.0 with no length: read until close, accepted.
    let mut wire = b"HTTP/1.0 200 OK\r\nContent-Type: text/event-stream\r\n\r\n".to_vec();
    wire.extend_from_slice(ok.as_bytes());
    let (addr, server) = serve(move |st| {
        let _ = st.write_all(&wire);
    });
    assert!(s.run(addr, &CancelToken::new()).unwrap().stream_complete);
    server.join().unwrap();
    // Other versions are refused, even with a valid stream behind them.
    for version in ["HTTP/2", "HTTP/1.2", "HTTP/0.9", "http/1.1", "HTTP/1.11"] {
        let mut wire = format!(
            "{version} 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n",
            ok.len()
        )
        .into_bytes();
        wire.extend_from_slice(ok.as_bytes());
        let (addr, server) = serve(respond(wire));
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::Malformed),
            "{version}"
        );
        server.join().unwrap();
    }
    // 1xx, other 2xx and every 3xx are Malformed. A redirect is never followed:
    // its target listener sees no connection.
    let (target, target_addr) = silent();
    for status in [
        "100 Continue",
        "101 Switching Protocols",
        "103 Early Hints",
        "201 Created",
        "202 Accepted",
        "204 No Content",
        "206 Partial Content",
        "301 Moved Permanently",
        "302 Found",
        "303 See Other",
        "307 Temporary Redirect",
        "308 Permanent Redirect",
    ] {
        // A complete, valid event stream under each status: only the status
        // makes the response unacceptable.
        let mut wire = head(
            status,
            &[
                format!("Location: http://{target_addr}/v1/responses"),
                "Content-Type: text/event-stream".into(),
                format!("Content-Length: {}", ok.len()),
            ],
        );
        wire.extend_from_slice(ok.as_bytes());
        let (addr, server) = serve(respond(wire));
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::Malformed),
            "{status}"
        );
        server.join().unwrap();
    }
    assert_no_connection(&target);
}

#[test]
fn fragments_of_the_secret_alone_do_not_trigger_a_refusal() {
    let s = setup("openai-api");
    // SECRET is sk-te"st\vAlue-9x. None of these carries it whole, in any
    // covered form, once whitespace is removed and case is folded.
    let created = event("response.created", serde_json::json!({"note": "SK-TE"}));
    let delta_a = event(
        "response.output_text.delta",
        serde_json::json!({"delta": "st\\VALUE"}),
    );
    let delta_b = event(
        "response.output_text.delta",
        serde_json::json!({"delta": "-9X and sk-tE|"}),
    );
    let done = event(
        "response.completed",
        serde_json::json!({"response":{"status":"completed","model":"native-api-model"}}),
    );
    let body = format!("{created}{delta_a}{delta_b}{done}");
    let (addr, server) = serve(respond(sse_response(body.as_bytes())));
    assert!(s.run(addr, &CancelToken::new()).is_ok());
    server.join().unwrap();
}

#[test]
fn a_secret_that_only_appears_once_whitespace_is_removed_is_refused_by_design() {
    // Documented false positive: fail closed. A legitimate text that spells the
    // secret with a space inside is refused like a leak.
    let s = setup("openai-api");
    let body = stream_with_text("openai-api", "sk-te\" st\\vAlue-9x");
    let (addr, server) = serve(respond(sse_response(body.as_bytes())));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::SecretEcho)
    );
    server.join().unwrap();
}

#[test]
fn a_payload_with_deeply_nested_long_keys_is_refused_with_limit() {
    let s = setup_with("openai-api", 5_000, 65_536);
    // 60 levels of 100-byte keys: a 6 KiB path, far over the 1 KiB path bound.
    let mut value = serde_json::json!("v");
    for level in 0..60 {
        let key = format!("{level:03}{}", "k".repeat(97));
        value = serde_json::json!({ key: value });
    }
    let body = format!("data: {value}\n\n");
    let (addr, server) = serve(respond(sse_response(body.as_bytes())));
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Limit));
    server.join().unwrap();
}

#[test]
fn the_redaction_scan_stops_between_passes_on_a_deadline_or_a_cancel() {
    let redactor = Redactor::new(&[SECRET]).unwrap();
    let frames = "data: {\"type\":\"t\",\"a\":\"nothing\"}\n\n".repeat(50);
    assert_eq!(
        redactor.scan_sse(frames.as_bytes(), &|| Err(TransportError::Cancelled)),
        Err(TransportError::Cancelled)
    );
    let calls = std::cell::Cell::new(0usize);
    let stop_after_ten = || {
        calls.set(calls.get() + 1);
        if calls.get() > 10 {
            Err(TransportError::Timeout)
        } else {
            Ok(())
        }
    };
    assert_eq!(
        redactor.scan_sse(frames.as_bytes(), &stop_after_ten),
        Err(TransportError::Timeout)
    );
    assert!(calls.get() <= 11, "the scan ignored the check");
    assert_eq!(redactor.scan_sse(frames.as_bytes(), &|| Ok(())), Ok(false));
}

#[test]
fn a_complete_stream_without_framing_that_never_closes_ends_at_the_deadline() {
    let s = setup_with("openai-api", 400, 8192);
    let body = stream_with_text("openai-api", "x");
    let mut wire = head("200 OK", &["Content-Type: text/event-stream".into()]);
    wire.extend_from_slice(body.as_bytes());
    let (addr, server) = serve(move |st| {
        st.write_all(&wire).unwrap();
        hold(st);
    });
    let started = Instant::now();
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Timeout)
    );
    assert!(started.elapsed() < Duration::from_secs(3));
    server.join().unwrap();
}

#[test]
fn a_connection_reset_before_any_response_byte_is_io_not_truncated() {
    let s = setup("openai-api");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        // Wait for the request, then close without reading it: the kernel
        // answers with a reset, not a FIN.
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut byte = [0u8; 1];
        while stream.peek(&mut byte).map(|n| n == 0).unwrap_or(false) {}
        drop(stream);
    });
    assert_eq!(s.run(addr, &CancelToken::new()), Err(TransportError::Io));
    server.join().unwrap();
}

#[test]
fn the_event_stream_media_type_is_case_insensitive() {
    for host in HOSTS {
        let s = setup(host);
        let body = stream_with_text(host, "x");
        let mut wire = head(
            "200 OK",
            &[
                "Content-Type: Text/Event-Stream; charset=UTF-8".into(),
                format!("Content-Length: {}", body.len()),
            ],
        );
        wire.extend_from_slice(body.as_bytes());
        let (addr, server) = serve(respond(wire));
        assert!(s.run(addr, &CancelToken::new()).unwrap().stream_complete);
        server.join().unwrap();
    }
}

#[test]
fn a_chunked_body_of_one_byte_chunks_within_the_limit_is_accepted() {
    let s = setup_with("openai-api", 20_000, 32 * 1024);
    // Comment lines pad the stream to about 30 KiB, each byte in its own chunk:
    // 6 wire bytes per decoded byte, more than four times the limit.
    let pad = format!(": {}\n", "p".repeat(30_000));
    let body = format!("{pad}{}", stream_with_text("openai-api", "x"));
    assert!(body.len() <= 32 * 1024);
    let mut wire = chunked_head();
    for byte in body.as_bytes() {
        wire.extend_from_slice(format!("1\r\n{}\r\n", *byte as char).as_bytes());
    }
    wire.extend_from_slice(b"0\r\n\r\n");
    let (addr, server) = serve(respond(wire));
    assert!(s.run(addr, &CancelToken::new()).unwrap().stream_complete);
    server.join().unwrap();
}

#[test]
fn an_ipv6_scope_id_is_not_approved() {
    use std::net::{Ipv6Addr, SocketAddrV6};
    let scoped = SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 8123, 0, 1));
    assert_eq!(
        ApprovedEndpoint::new(SupplementalBridgeKind::OpenAiCompatibleApi, scoped),
        Err(TransportError::Refused)
    );
    let plain = SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 8123, 0, 0));
    assert!(ApprovedEndpoint::new(SupplementalBridgeKind::OpenAiCompatibleApi, plain).is_ok());
}

#[test]
fn a_failed_terminal_event_is_an_error_not_a_successful_run() {
    let cases = [
        (
            "openai-api",
            event("response.created", serde_json::json!({}))
                + &event("response.failed", serde_json::json!({})),
        ),
        (
            "openai-api",
            event("response.created", serde_json::json!({}))
                + &event("response.incomplete", serde_json::json!({})),
        ),
        (
            "anthropic-api",
            event(
                "message_start",
                serde_json::json!({"message":{"type":"message","role":"assistant"}}),
            ) + &event("error", serde_json::json!({})),
        ),
    ];
    for (host, body) in cases {
        let s = setup(host);
        let (addr, server) = serve(respond(sse_response(body.as_bytes())));
        assert_eq!(
            s.run(addr, &CancelToken::new()),
            Err(TransportError::ProviderFailed),
            "{body}"
        );
        server.join().unwrap();
    }
}

#[test]
fn one_rule_decides_whether_the_last_frame_is_finished() {
    let body = stream_with_text("openai-api", "x");
    let outcome = TransportOutcome {
        termination: TransportTermination::Exited,
        exit_code: Some(0),
        elapsed_ms: 1,
    };
    let decode = |bytes: &[u8]| {
        OpenAiResponsesAdapter
            .decode_stream(bytes, outcome.clone(), 8192)
            .unwrap()
            .stream_complete
    };
    assert!(decode(body.as_bytes()));
    assert!(decode(body.replace('\n', "\r\n").as_bytes()));
    assert!(!decode(format!("{body} ").as_bytes()));
    assert!(!decode(format!("{body}\n ").as_bytes()));
    // The transport applies the same rule and refuses the stream as cut.
    let s = setup("openai-api");
    let (addr, server) = serve(respond(sse_response(format!("{body} ").as_bytes())));
    assert_eq!(
        s.run(addr, &CancelToken::new()),
        Err(TransportError::Truncated)
    );
    server.join().unwrap();
}

#[test]
fn a_secret_of_the_maximum_size_builds_quickly_and_its_echo_is_refused() {
    let value: String = (0..MAX_SECRET_BYTES)
        .map(|i| char::from(b'A' + (i % 26) as u8))
        .collect();
    assert_eq!(value.len(), MAX_SECRET_BYTES);
    let s = setup("openai-api");
    let started = Instant::now();
    let credential = Secret::new(value.clone()).unwrap();
    let (listener_addr, server) = {
        let body = stream_with_text("openai-api", &value);
        serve(respond(sse_response(body.as_bytes())))
    };
    let transport = ProviderTransport::new(
        ApprovedEndpoint::new(s.kind, listener_addr).unwrap(),
        credential,
    );
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "building the redactor took {:?}",
        started.elapsed()
    );
    // `Credential` here would mean the automaton build was swallowed into None.
    assert_eq!(
        transport.execute(
            s.adapter,
            &s.prepared,
            &s.key,
            &s.validated,
            "run-1",
            &CancelToken::new()
        ),
        Err(TransportError::SecretEcho)
    );
    server.join().unwrap();
}

// Control coverage matrix cells (issue #153, `docs/control-coverage-matrix.md`).

/// The streams of `secret_streams` are OpenAI shaped. These are the Anthropic
/// structures that can carry text or a label, each with the secret in a form the
/// scan covers. The `error` event is a provider failure whatever it carries, so
/// its control is `ProviderFailed`, not success.
fn anthropic_secret_streams() -> Vec<(&'static str, String, String)> {
    let escaped = json_escaped(SECRET);
    let delta = |kind: &str, field: &str, value: &str| {
        event(
            "message_start",
            serde_json::json!({"message":{"type":"message","role":"assistant","model":"native-api-model"}}),
        ) + &format!(
            "event: content_block_delta\ndata: {{\"type\":\"content_block_delta\",\"delta\":{{\"type\":\"{kind}\",\"{field}\":\"{value}\"}}}}\n\n"
        ) + &event("message_stop", serde_json::json!({}))
    };
    let failure = |value: &str| {
        format!(
            "event: error\ndata: {{\"type\":\"error\",\"error\":{{\"type\":\"overloaded_error\",\"message\":\"{value}\"}}}}\n\n"
        )
    };
    let label = |value: &str| {
        event(
            "message_start",
            serde_json::json!({"message":{"type":"message","role":"assistant","model": value}}),
        ) + &event("message_stop", serde_json::json!({}))
    };
    let encoded = b64(SECRET.as_bytes(), STD);
    let hex = join(SECRET.bytes().map(|b| format!("{b:02x}")));
    vec![
        (
            "text delta",
            delta("text_delta", "text", &escaped),
            delta("text_delta", "text", "x"),
        ),
        (
            "thinking delta",
            delta("thinking_delta", "thinking", &escaped),
            delta("thinking_delta", "thinking", "x"),
        ),
        (
            "tool input json delta",
            delta("input_json_delta", "partial_json", &escaped),
            delta("input_json_delta", "partial_json", "x"),
        ),
        (
            "text delta, base64",
            delta("text_delta", "text", &encoded),
            delta("text_delta", "text", "c2stdGVzdA=="),
        ),
        (
            "text delta, hex",
            delta("text_delta", "text", &hex),
            delta("text_delta", "text", "736b"),
        ),
        ("error event message", failure(&escaped), failure("x")),
        (
            "model label in message_start",
            label(&escaped),
            label("native-api-model"),
        ),
    ]
}

#[test]
fn an_anthropic_response_that_carries_the_secret_is_refused_in_every_structure() {
    let s = setup("anthropic-api");
    for (name, with_secret, control) in anthropic_secret_streams() {
        let (addr, server) = serve(respond(sse_response(with_secret.as_bytes())));
        let got = s.run(addr, &CancelToken::new());
        server.join().unwrap();
        assert_eq!(got, Err(TransportError::SecretEcho), "{name}");
        no_leak(&got.unwrap_err());
        // Same structure without the secret: the refusal above comes from the
        // secret and not from the shape.
        let (addr, server) = serve(respond(sse_response(control.as_bytes())));
        let got = s.run(addr, &CancelToken::new());
        server.join().unwrap();
        if name == "error event message" {
            assert_eq!(got, Err(TransportError::ProviderFailed), "{name} control");
        } else {
            assert!(got.is_ok(), "{name} control: {got:?}");
        }
    }
}

#[test]
fn an_anthropic_secret_split_between_two_deltas_is_refused() {
    let s = setup("anthropic-api");
    let escaped = json_escaped(SECRET);
    let (a, b) = escaped.split_at(7);
    let delta = |value: &str| {
        event(
            "content_block_delta",
            serde_json::json!({"delta":{"type":"text_delta","text": value}}),
        )
    };
    let body = event(
        "message_start",
        serde_json::json!({"message":{"type":"message","role":"assistant","model":"native-api-model"}}),
    ) + &delta(&json_unescaped(a))
        + &delta(&json_unescaped(b))
        + &event("message_stop", serde_json::json!({}));
    let (addr, server) = serve(respond(sse_response(body.as_bytes())));
    let got = s.run(addr, &CancelToken::new());
    server.join().unwrap();
    assert_eq!(got, Err(TransportError::SecretEcho));
}

fn json_unescaped(escaped: &str) -> String {
    // `escaped` is a prefix or suffix of an escaped value: the cut must not land
    // inside an escape sequence for the text to be valid on its own.
    let text = format!("\"{escaped}\"");
    serde_json::from_str(&text).unwrap_or_else(|_| escaped.to_owned())
}

fn assert_requested_model_not_reported(s: &Setup, evidence: &RuntimeEvidence) {
    assert!(evidence.executed_models.is_empty(), "{}", s.host);
    assert!(
        evidence
            .missing_evidence
            .iter()
            .any(|m| m == "model.runtime_unknown"),
        "{}",
        s.host
    );
    let printed = serde_json::to_string(evidence).unwrap();
    assert!(!printed.contains("exact-test-model"), "{}", s.host);
}

#[test]
fn a_response_without_a_usable_model_label_never_inherits_the_requested_model() {
    for host in HOSTS {
        let s = setup(host);
        let unusable: Vec<(&str, String)> = if host == "openai-api" {
            vec![
                (
                    "no model field",
                    event("response.created", serde_json::json!({}))
                        + &event(
                            "response.completed",
                            serde_json::json!({"response":{"status":"completed"}}),
                        ),
                ),
                (
                    "unsafe label",
                    event("response.created", serde_json::json!({}))
                        + &event(
                            "response.completed",
                            serde_json::json!({"response":{"status":"completed","model":"exact test/model"}}),
                        ),
                ),
                (
                    "label not at the model path",
                    event(
                        "response.completed",
                        serde_json::json!({"response":{"status":"completed"},"model":"exact-test-model","metadata":{"model":"exact-test-model"}}),
                    ),
                ),
            ]
        } else {
            vec![
                (
                    "no model field",
                    event(
                        "message_start",
                        serde_json::json!({"message":{"type":"message","role":"assistant"}}),
                    ) + &event("message_stop", serde_json::json!({})),
                ),
                (
                    "unsafe label",
                    event(
                        "message_start",
                        serde_json::json!({"message":{"type":"message","role":"assistant","model":"exact test/model"}}),
                    ) + &event("message_stop", serde_json::json!({})),
                ),
                (
                    "label not at the model path",
                    event(
                        "message_start",
                        serde_json::json!({"model":"exact-test-model","message":{"type":"message","role":"assistant"}}),
                    ) + &event("message_stop", serde_json::json!({})),
                ),
            ]
        };
        for (name, body) in unusable {
            let (addr, server) = serve(respond(sse_response(body.as_bytes())));
            let evidence = s
                .run(addr, &CancelToken::new())
                .unwrap_or_else(|e| panic!("{host} {name}: {e:?}"));
            server.join().unwrap();
            assert!(evidence.stream_complete, "{host} {name}");
            assert_requested_model_not_reported(&s, &evidence);
        }
        // Control: a usable label is reported as what the provider named, and
        // it is not the requested model.
        let (addr, server) = serve(respond(sse_response(
            stream_with_text(host, "x").as_bytes(),
        )));
        let evidence = s.run(addr, &CancelToken::new()).unwrap();
        server.join().unwrap();
        assert_eq!(evidence.executed_models.len(), 1);
        assert_eq!(
            evidence.executed_models[0].model.as_str(),
            "native-api-model"
        );
        assert!(
            !evidence
                .missing_evidence
                .iter()
                .any(|m| m == "model.runtime_unknown")
        );
    }
}

#[test]
fn a_prepared_request_is_refused_for_another_authorization_before_any_connection() {
    for host in HOSTS {
        let s = setup(host);
        let (listener, addr) = silent();
        // Same request and same bytes, authorized under a different policy: only
        // the authorization digest differs.
        let other_policy = validated_under_policy(host, 5_000, 8192, |_| {}, &"e".repeat(64));
        assert_eq!(other_policy.request(), s.validated.request());
        assert_ne!(
            other_policy.authorization_digest(),
            s.validated.authorization_digest()
        );
        // A different prompt: the context and the payload no longer match.
        let other_prompt = validated_with(host, 5_000, 8192, |r| r.prompt = "OTHER_PROMPT".into());
        // A different effort level, which the provider body also carries.
        let other_effort = validated_with(host, 5_000, 8192, |r| r.effort = EffortLevel::Xhigh);
        // A different receipt.
        let other_receipt = validated_with(host, 5_000, 8192, |r| r.receipt_id = "f".repeat(64));
        let endpoint = ApprovedEndpoint::new(s.kind, addr).unwrap();
        let transport = ProviderTransport::new(endpoint, Secret::new(SECRET.into()).unwrap());
        for (label, other) in [
            ("policy", &other_policy),
            ("prompt", &other_prompt),
            ("effort", &other_effort),
            ("receipt", &other_receipt),
        ] {
            assert_eq!(
                transport.execute(
                    s.adapter,
                    &s.prepared,
                    &s.key,
                    other,
                    "run-1",
                    &CancelToken::new()
                ),
                Err(TransportError::Envelope),
                "{host}: {label}"
            );
        }
        assert_no_connection(&listener);
        // Control: the authorization the request was prepared for connects.
        let (addr, server) = serve(respond(sse_response(
            stream_with_text(host, "x").as_bytes(),
        )));
        assert!(s.run(addr, &CancelToken::new()).is_ok(), "{host}: control");
        server.join().unwrap();
    }
}

#[test]
fn a_provider_label_that_does_not_match_the_adapter_cannot_be_prepared() {
    let authority = EnvelopeAuthority::from_seed(&[7; 32]);
    let for_openai = validated_with("openai-api", 5_000, 8192, |_| {});
    let for_anthropic = validated_with("anthropic-api", 5_000, 8192, |_| {});
    assert!(matches!(
        AnthropicMessagesAdapter.prepare(&for_openai, &authority, "run-1", TOKEN_CEILING),
        Err(BridgeError::Invalid)
    ));
    assert!(matches!(
        OpenAiResponsesAdapter.prepare(&for_anthropic, &authority, "run-1", TOKEN_CEILING),
        Err(BridgeError::Invalid)
    ));
    assert!(
        OpenAiResponsesAdapter
            .prepare(&for_openai, &authority, "run-1", TOKEN_CEILING)
            .is_ok()
    );
    assert!(
        AnthropicMessagesAdapter
            .prepare(&for_anthropic, &authority, "run-1", TOKEN_CEILING)
            .is_ok()
    );
}
