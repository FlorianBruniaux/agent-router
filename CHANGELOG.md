# Changelog

All notable changes to this project are documented in this file.

The format follows Keep a Changelog 1.1.0:
https://keepachangelog.com/en/1.1.0/

`0.0.1` is the first tagged version. It is a source tag for evaluation: nothing
is published, signed or installed by it, and it is not a final release. Public
release is still gated by license, security and native host evidence (see
[remaining acceptance](docs/remaining-acceptance.md)). The CI workflows did not
run for this tag (the GitHub Actions jobs were not started for billing
reasons); every change was verified locally on macOS.

## [Unreleased]

Status reconciliation, 2026-10-27: the source below is integrated through
merge #195 (`492c956`). Local source and extracted-archive checks passed;
GitHub jobs on that merge did not start because of billing/spending restrictions.
Pinned native records qualify their own source/binary combinations, not every
subsequent edit. Context-v4 and the five composed Linux inline-diff cases remain
unexecuted. No general cost/quality gain or automatic daily host integration is
established. The separately published `agent-router-core` snapshot is not an
automatically synchronized release of this development tree.

### Changed

- 2026-12-17: record seven owner decisions as ADRs 0059 to 0065. Outcome-adjusted priors (#240), Claude Advisor support (#142), cache-aware transitions (#141), a Claude Code mod with parent-request routing (#124) and a provider credential broker (#154) are NO-GO for now, each with a reopening trigger. ADR 0064 drops the direct versus ACP comparison matrix of #131 (amends 0026). ADR 0065 sets the advisory report threshold at 5 recorded outcomes (amends 0054). Documentation only.
- 2026-12-03: move `ed25519-dalek` from 2.2.0 to 3.0.0 (#271), which resolves `curve25519-dalek` 5.1.0 and clears RUSTSEC-2026-0620 on the Rust 1.85 pin. A throwaway cross-check over 256 seeds and four message lengths gave identical public keys and signatures, and 2.2.0 signatures passed 3.0.0 `verify_strict`. `sha2` stays at 0.11.0 through the lockfiles because 0.11.3 declares Rust 1.88.
- 2026-12-01: refresh the English README overview in the ivory, graphite and orange visual style. Show constraint-first routing, explained refusal, phase recommendations, manual choice and the separately gated supervised path. Retain the public Gemini prompts, original response bytes and source-linked provenance. The French overview and secondary infographics remain unchanged.
- 2026-11-02: `stable-v2` advice now sets the preferred effort per stage from risk and task kind, from a table of declared priors, not measurements (plan / execute / verify: low `medium / low / medium`, medium `high / medium / medium`, high `high / medium / high`, critical `xhigh / high / xhigh`; `architecture` and `migration` plan +1, `security` and `review` verify +1, `explore` verify -1, within `low` to `max`) (#236, [ADR 0054](docs/adr/0054-advisory-stable-v2-policy.md)). An effort the host does not offer falls back to the nearest supported level, and the `scoring` object reports `effort`, `effort_target` and `effort_provenance` (`policy_table` or `fallback`), a `table_digest`, `effort_basis` and `effort_cost: "not_modelled"`. `stable-v1` efforts are unchanged. A medium-risk implement task now verifies at `medium` instead of `high` by default.
- 2026-11-02: add the compiled `stable-v2` advisory scoring policy ([ADR 0054](docs/adr/0054-advisory-stable-v2-policy.md), #235). Each stage gets a quality target from risk and task kind, plans are ranked by total shortfall, then cost, summed quality, latency and model key, and `critical` risk requires the strongest eligible verifier (`verification.critical.not_max_quality`). `advise --policy stable-v1|stable-v2` defaults to `stable-v2`; `route --policy` defaults to `stable-v1`, and the local route API stays on `stable-v1`. `stable-v1` is unchanged, and `advise --policy stable-v1` reproduces the earlier advice byte for byte. The advise report stays at version 1 and gains a `scoring` object (target, chosen quality, shortfall and reason codes `catalog.stage.dominated`, `catalog.cost.equal`, `catalog.unrated`). On `codex-core-v3` the plan stage is `gpt-6.1-sol` for every task, which the report states instead of implying differentiation. Replaying a saved `advise` decision through `route` now needs `--policy` set to the decision's `policy_version`. Effort per stage is not yet risk-aware (#236). The margins and kind adjustments are declared priors, not measurements.
- 2026-11-02: `feedback --store` and `policy --store` accept a path relative to the working directory instead of failing with `feedback.invalid`. The CLI resolves it against the current directory before opening the store; `FeedbackStore::open` still requires an absolute path and absolute paths behave as before. The output does not name the resolved path.
- 2026-11-02: `advise` reports a skill blocked only by a host capability that was not observed as `capability_unknown` instead of `capability_not_supported`, with a hint naming the fact that would settle it (`--declare-capability tools`, declared, never verified) (#244). `capability_not_supported` now means the host is known to lack the capability. On a Codex host every capability is unknown, so `tdd` and `security-guardian` were mislabelled before. Policy eligibility is unchanged.
- 2026-10-28: license the project under Apache-2.0 instead of FSL-1.1-ALv2, with SPDX headers on source files, a `REUSE.toml` and an SPDX header CI check ([ADR 0050](docs/adr/0050-apache-2-license.md)). `NOTICE` must be kept by redistributions. The change is irreversible for published code. Earlier entries describe the license at their date.

### Added

- 2026-11-14: add `integrations/daily/ar.py` (`aradv`), a user-side wrapper for a daily `stable-v1` versus `stable-v2` trial ([daily trial](docs/daily-trial.md)). It runs `advise --compare-policies`, picks an arm (`--policy`, else 50/50 on the last hex digit of `request_hash`) and starts one session of the operator's own Claude Code or Codex on the arm's execute model, effort capped at `high` by default (`--effort-cap`). The session plans and executes itself; an `ar-verifier` subagent on the verify model is defined through `--agents` only for `high` or `critical` risk or with `--verify`. An earlier draft with an Opus `ar-planner` subagent was dropped: on its first real run (2026-11-04) the session passed its own `model` to both subagents, which beats their definition, and published measurements favour one session over delegated planning. Afterwards it reads the session and subagent transcripts to estimate Claude cost with a shipped list-price table (`claude-pricing.json`; `claude-haiku-5-5` has no price in the repo, so its runs cost UNKNOWN) and to check which models ran, records `--followed` or `--overridden` accordingly, asks one question about the result and calls `feedback advisory-record`. Efforts are not visible in transcripts; Codex cost, tokens and adherence stay UNKNOWN. The product launches nothing. Tests in `scripts/test-daily-ar.py` use fake hosts and the real binary, with no provider.
- 2026-11-03: add the `claude-core-v2` Claude Code catalog ([ADR 0057](docs/adr/0057-claude-core-v2-declared-ratings.md), proposed, #218). It is `claude-core-v1` with quality, cost, stages and source set on all five entries: costs are the published first-party output prices relative to Fable 5.1 (Fable 5.1 1000000, Opus 5.5 400000, Sonnet 5.5 200000, Haiku 4.5 100000, Haiku 5.5 10000), and qualities and stages are a proposed declaration mirroring the `codex-core-v3` tiers (Fable 990000 and Opus 970000 on all stages, Sonnet 860000 on execute and verify, Haiku 5.5 690000 and Haiku 4.5 650000 on execute). Latency stays unrated. With a host listing the four current models, `advise` under `stable-v2` gives six distinct plans over the seven golden cases with `selection_basis: catalog_policy_prior`, instead of `claude-haiku-4-5-20251001` everywhere by tie-break. `claude-core-v1` is unchanged; the golden matrices gain a `claude-v2-rated-declared-tools` variant and keep their earlier rows. The numbers are not measurements.
- 2026-11-03: `feedback advisory-report` (schema 4, hash domain
  `advisory-outcome-report-v4`) adds `cost_microusd` and `tokens` to every
  followed and overridden side, including each `groups[]` entry and each
  `paired_trials.arms[]` entry, so two advisory policies can be compared on
  spending. Each is `{records, total, mean}` over the outcomes that state the
  value; `mean` is null below five known values and a missing value is never a
  zero. A fifth interpretation note says the totals are self-reported and not
  comparable across task mixes ([ADR 0058](docs/adr/0058-advisory-report-cost-aggregates.md)).
- 2026-11-02: advisory outcomes keep the `request_hash` of the saved advice as their pairing key ([ADR 0056](docs/adr/0056-advisory-outcome-pairing-key.md), #255, amends ADR 0052). `advise` adds `request_hash` to `advice.json`; `advisory-record` copies it, takes the hash of `compare.json` for every arm of a comparison and refuses an arm that states another one. The feedback store moves to `user_version` 4: one transaction adds a nullable `request_hash` column, earlier outcomes keep their bytes and read as UNKNOWN, and a version 4 store is refused by older binaries. `feedback advisory-report` moves to `schema_version` 3 (`advisory-outcome-report-v3`): `paired_trials` replaces `not_available` with counts by `request_hash` (#239), one arm per `policy_version` and `catalog_version`, each trial counted once per arm, arms never merged, rates hidden below `minimum_sample`, and `unpaired_decisions`, `unknown_request_hash` and `ambiguous_trials` beside them. Following neither plan of a comparison is still one `--overridden` record per policy.
- 2026-11-02: `advise --skill-candidates <file>` reads skills named by an external router as a candidate document v1 and reports every candidate as `declared` (#237, [ADR 0055](docs/adr/0055-declared-external-skill-candidates.md)). Under `stable-v2` a stage gets at most 2 skills (`--skill` first, then score, then id) and a file candidate needs a score of at least 300000; skills are chosen after the plan and never change the models. `stable-v1` is unchanged: no cap, no floor. Only trusted catalog skills attach; a candidate outside the catalog is reported as `outside_catalog_suggested` (the two best) or `outside_catalog` and never attached. Rows gain `source`, `score_micros` and `provenance`, and the statuses `below_floor`, `outside_catalog_suggested`, `outside_catalog` and `operator_declared`. New refusals: `advisory.skill_candidates.too_many`, `advisory.skill_candidate.invalid_id`, `advisory.skill_candidates.source_invalid`, plus the `retrieval.*` codes of the document. The score floor applies to the producer's score, whose scale and calibration are UNKNOWN.
- 2026-11-02: `feedback advisory-report` also groups the latest outcome of each decision by (`policy_version`, `risk`) in a new `groups` array, sorted by version then risk, so `stable-v1` and `stable-v2` are never mixed (#239). A group prints `decisions`, `insufficient_sample` and, per side, the counts and UNKNOWN fields; rates are null below `minimum_sample` (5 decisions, a declared constant). The report moves to `schema_version` 2 and hash domain `advisory-outcome-report-v2`; `overall` and `task_kinds` are unchanged. It adds `interpretation_notes` (self-selected sample, overrides on harder tasks, user-editable `advice.json`) and `paired_trials: "not_available"`: paired counting waits for #255 and nothing is paired from other fields. The store schema is unchanged.
- 2026-11-02: add `advise --compare-policies` (#246): one request decided under `stable-v1` and `stable-v2`, printed per stage (model, effort, same or differs) and, with `--output-directory`, saved as `stable-v1/` and `stable-v2/` exports with distinct `decision_id`s plus a `compare.json` that carries one `request_hash`. `feedback advisory-record --policy <name>` binds an outcome to the chosen decision. The store schema is unchanged and stores no `request_hash`. Nothing is run. See [comparison](docs/advisory-route.md#compare-the-two-policies-on-one-task).
- 2026-11-02: add a quick entry to `advise` (#245): `--text`, `--kind`, `--risk`, `--scope` and `--budget MICROUSD:MS:TOKENS` replace the task and risk-context files, with optional flags for every other fact. Risk, budget and scope are never defaulted, nor the environment and reversibility of a `migration`: when absent the normalizer asks for them. Other unstated facts take fixed documented values, reported with the new provenance `defaulted`; nothing is inferred from the text. With every flag equal to its default the report is byte-identical to the file path. `feedback advisory-record` accepts the advice directory and `--followed` or `--overridden` as shorthands for `--adherence`. See [quick entry](docs/advisory-route.md).
- 2026-11-01: add `gpt-6.1-terra` to `codex-core-v2` as an unrated entry (efforts `low` through `ultra`, inferred from the tier pattern, not observed), so a declared Codex host listing it is no longer refused with `advisory.model.unknown`.
- 2026-11-01: add the `codex-core-v3` catalog ([ADR 0053](docs/adr/0053-codex-core-v3-owner-declared-ratings.md)): `codex-core-v2` with owner-declared ratings for `gpt-6.1-sol`, `gpt-6-sol`, `gpt-6.1-terra` and `gpt-6-luna` (source `operator-declared-policy-prior`; cost, latency, capabilities and stages mirrored from the GPT-5.6 tier). `gpt-6-astra` stays unrated. The ratings are not measured. Because a plan scores its weakest stage, the plan stage still picks `gpt-5.6-sol` when a terra model is in the plan. `advise` docs now use v3.
- 2026-10-31: add `feedback advisory-record` and `feedback advisory-report` (#219). After doing a task by hand, record whether the saved `advise` recommendation was followed or overridden (and which model, effort and skills were used instead), how it ended (`accepted_as_is`, `accepted_after_rework`, `abandoned`) and any host-reported cost or tokens, bound to the advice `decision_id` under the existing collection consent. Advising the same task again gives the same id: a different outcome is stored as the next attempt and the report counts the latest once. Identifiers are checked for syntax, with no path separator, and task kind, risk and recommended phases come from the user's own `advice.json`. The report compares followed with overridden per task kind and prints the sample size and UNKNOWN counts next to every rate; a missing cost stays UNKNOWN, no prompt, path or free text is stored, and costs are not compared. `feedback export` and `purge` cover the new records; the feedback store moves to schema version 3 (an older binary refuses it). A personal report is not evidence of a general gain; comparative evaluation stays with #5. See [feedback](docs/feedback.md#advisory-outcomes) and [ADR 0052](docs/adr/0052-advisory-outcome-record.md). Local tests only; the records are self-reported and unverified.
- 2026-10-31: add `claude-fable-5-1` and `claude-haiku-5-5` to the operator-declared `claude-core-v1` catalog and declare `tools` on all five entries. The ids come from the model list the coding agent's runtime gave on 2026-10-31; they are operator-declared, not observed in a stream, and not proof that an account offers them. The `tools` declaration is a model-side prior only: a task requiring `tools` still gets a route only when the host snapshot lists the capability (`CapabilitiesSatisfied`). Route and `advise` tests cover both outcomes.

- 2026-10-28: add `advise`, an advisory route for one complete task (#217). It maps a `task-guide` task to a route request, labels each fact `declared`, `discovered`, `verified` or `unknown`, reports scope, budget, mutations and sensitivity as not enforced, and ends with the next manual action. Works with the Codex catalogs and `claude-core-v1`; a selection among unrated models is reported as a tie-break. Nothing is executed. See the [advisory route guide](docs/advisory-route.md) and [ADR 0051](docs/adr/0051-advisory-task-route.md).
- 2026-10-28: add the [claude-router regression matrix](docs/claude-router-regression-matrix.md) for T01 to T14 (#143) with a disposition and test per row, plus 10 offline regression tests for decision-boundary mass, deadline, failure-code and no-echo cases and Claude stream model identity and tool-error cases. Parent routing, cache economics, context fit and hysteresis rows stay deferred; this does not close #143 and is not native qualification.
- 2026-10-29: add `scripts/docker_lifecycle.py` (#212), a development-harness contract for Docker qualification resources: lifecycle labels, flock leases, evidence-first teardown, crash reconciliation, LRU shared-cache budget, read-only preview and JSON receipts. No global prune; no existing launcher or historical resource is changed or deleted. Unit tests pass without Docker; the real-daemon tests were not run in the authoring session. See [Docker resource lifecycle](docs/docker-resource-lifecycle.md).
- 2026-10-29: add opt-in `observe --schema-version 5` with advisory run findings (#119): five deterministic rules over the v4 report (repeated failed attempts, unconfirmed cleanup, late result after cancel, missing attempt evidence, and a duration rule that stays suppressed until #117). Each outcome is a finding with fact, hypothesis, requirements to preserve, a discriminating check and event references, or a named suppression. v4 timeline attempts gain `cancel_request_sequence`. Findings are advisory only and change no routing, approval or execution; v1 to v4 projection code is not modified. See [run observation](docs/run-observation.md) and [ADR 0049](docs/adr/0049-run-findings.md). Local tests only; no provider, no timing rule.

- 2026-10-28: add opt-in `observe --schema-version 4` with a bounded, redacted, read-only run timeline (#118): at most 64 journal-ordered entries from a closed kind allowlist, a ten-phase summary, and separate approval, logical cancellation, recorded cleanup and verification facts. Applied model and effort, acceptance of the exact revision, notification loss, timestamps and physical cleanup stay `unknown`. The v1 to v3 code paths are not modified in the diff, and the frozen v1 output test passes; no golden file pins v2 or v3. The v4 JSON still carries the v3 `known.events` (up to 4,096 references); 64 bounds only `timeline.entries`. See [run observation](docs/run-observation.md) and [ADR 0048](docs/adr/0048-run-timeline-projection.md). Local tests only; no provider, native replay or trusted duration.
- 2026-10-28: add the operator-declared `claude-core-v1` policy catalog with three unrated entries, route tests and a Claude Code quick-start example (#218). Entries declare no capability, rating or price; `tools` stays UNKNOWN. No passive discovery exists for Claude Code, and `catalog refresh` refuses a Claude native-stream snapshot because it carries no efforts. The identifiers are not proof that an account offers them.
- 2026-10-26: include the exact captured UTF-8 diff in fresh application and resume reviews, bound to the artifact hash with a 131,072-byte display limit (#211). Missing or changed artifacts refuse presentation. Local tests pass; the five composed Linux display/approval/resume cases were not run. See the [resume protocol](docs/reference/finite-application-resume.md).

- 2026-10-26: extend the versioned Codex catalog to nine identifiers (#213). Six added profiles remain unrated with conservative penalties and no declared capabilities; this is not evidence of model availability or tool support.

- 2026-10-26: retain the [complete fresh parent flow](docs/bench/fresh-finite-entry-2026-10-22/README.md#follow-up-one-complete-fresh-parent-flow) (#203) and response-loss/approval-refusal evidence (#201). These pinned scripted results preserve historical failures and distinguish transport, task verification and human acceptance.

- 2026-10-24: add explicit `finite-resume` for an eligible interrupted private application (#210), with fresh process-bound approval, a consumed intent before writing and refusal after partial writes or later edits. [Five pinned native cases](docs/bench/native-application-resume-2026-10-24/README.md) pass without a model; later diff-display changes have separate qualification limits.

- 2026-10-24: retain native owner-interruption and authored short-write observations (#208/#209). Reopening preserves history and later edits without automatic replay. Missing application completion remains UNKNOWN; in-place writes are not crash-atomic.

- 2026-10-23: add `finite-entry` with task normalization, observed capabilities, phase routing and explicit diagnostic/runtime approvals over `local_scripted` transport (#202). Add fixed public t02 verification, proof binding, private candidate acceptance/application and recovery contracts (#204–#207). The application mode requires the non-default `qualification-fresh-t02` feature and exact public fixture; it is not a general coding-task adapter. [Native application evidence](docs/bench/native-candidate-application-2026-10-23/README.md) covers exact acceptance and wrong-digest refusal without a model.

- 2026-10-22: exercise actual SIGKILL of a publication fixture before and after Git ref creation (#132). Restart preserves UNKNOWN for incomplete journal evidence, refuses replay and retains staged/unstaged user edits; a completed publication is the positive control. No production authority or native qualification changes.

- 2026-10-22: add a separately versioned [t02 v2 evaluator](docs/bench/t02-oracle-v2-2026-10-22/README.md) that detects unsigned sum overflow across multiple implementations (#174). Its explicit finite-fixture runtime mode preserves objective UNKNOWN, absent human acceptance, historical evidence and 8 GiB limits.

- 2026-10-21: add exact UTF-8 line windows and opt-in terminal SGR presentation with full session-local raw recall (#195, T1/T2). Preserve source bytes and existing quotas, bind presentation to approved commands and charge rereads without re-execution. Unknown control sequences return raw. These tools require explicit context policy, not automatic activation.

- 2026-10-21: probe the frozen t02 oracle with independently labelled controls in offline Linux at unchanged 8 GiB (#174). The [probe](docs/bench/t02-oracle-qualification-2026-10-21/README.md) exposes an accepted overflow defect, so the oracle remains unqualified; historical verdicts and runtime admission are unchanged.

- 2026-10-21: add an authored [finite context offline corpus](docs/bench/rtk-context-offline/README.md) with exact-output assertions, deterministic complete-JSON comparisons and signed reread accounting. Usage, cost and model success stay unknown; no native qualification or model is launched.

- 2026-10-21: add explicit [finite context profile v4](docs/bench/rtk-context-native-qualification/README.md) preparation, sealed policy/catalogue binding and schema-2 terminals with exact windows and raw recall. Keep legacy v3 bytes and 8 GiB unchanged; native Linux ARM64 qualification is not executed and no model is launched.

- 2026-10-16: bind producer-owned finite-client preparation to the existing durable runtime approval ([ADR 0036](docs/adr/0036-finite-client-runtime-approval.md)). Recheck live proof and queued ownership; generic execution remains closed. Keep 8 GiB unchanged; no admission or provider turn is enabled.

- 2026-10-15: add offline [evaluator qualification](docs/evaluator-qualification.md) with required-case comparisons, explicit inconclusive outcomes and retained verdict history (#174). Supplied oracle claims do not establish independent qualification or authorize adoption.
- 2026-10-15: bridge supplied physical-call usage to qualified pricing and existing accepted-revision accounting, with a separately allowlisted [portable pricing projection](docs/supplied-usage-pricing.md) (#120/#5). Incomplete totals remain unknown; no collector or provider call is added.
- 2026-10-15: reconstruct [retained M4 acceptance evidence](docs/bench/accepted-evidence-2026-10-15/README.md) using the existing calculator: three attempts, one subsequently accepted Router revision, unknown monetary totals. No trial is rerun and no savings are inferred.

### Changed

- 2026-12-13: move the toolchain and minimum Rust version from 1.85 to 1.100 (#274). The Linux finite client compiler path and `scripts/package-binary.py` now require Rust 1.100.1; retained qualification records built with 1.85.1 do not cover this toolchain.

### Fixed

- 2026-12-13: raise `rusqlite` to 0.41.1 (SQLite 3.54.1), which fixes RUSTSEC-2026-0459, and remove its audit ignore (#274).
- 2026-12-04: ignore RUSTSEC-2026-0459 in the dependency audit until the Rust toolchain bump (#275, tracked in #274). The affected `libsqlite3-sys` 0.37.0 stays in the build.
- 2026-12-03: raise `rustix` to 1.1.6 for RUSTSEC-2026-0486 and replace the yanked `pin-project-lite` 0.2.17 (#270), in `Cargo.lock` and `fuzz/Cargo.lock`. RUSTSEC-2026-0459 (`libsqlite3-sys`) stays open: its fix needs `rusqlite` 0.41, which declares Rust 1.89 ([dependency audit](docs/dependency-audit.md)).
- 2026-12-03: the `execution` tests resolve `/bin/cat` before sealing it as a sandbox program (#269). `ubuntu-latest` moved to 26.04, where programs digested without following links were refused with `request.read`; the cause is inferred from the runner image change and confirmed by the passing job.
- 2026-10-27: close public source-package dependencies for test support and the exact native C/Python fixture inputs (#199/#195), retaining path allowlists and Rust 1.85. The final extracted archive passes formatting, warnings-denied Clippy and all-feature workspace tests. This local export does not update the public repository or qualify native execution.

- 2026-10-26: accept supported Codex version output forms without weakening native binary pins (#213). Missing tool capability evidence remains UNKNOWN.

- 2026-10-22: retain complete Runtime attestations in the existing private event journal when a new verdict supersedes an inconclusive one (#132/#174). Commit history, current verdict and transition atomically; preserve legacy current records as observations at update time without inventing lost history.

- 2026-10-21: reject held-out comparisons that reuse supplied tuning case identities, including across evaluator versions (#174). Evaluator qualification schema 2 requires explicit tuning IDs; legacy tuning without IDs remains inconclusive. Oracle claims remain unverified.

- 2026-10-15: transfer [finite-client preparation resources](docs/adr/0035-finite-client-namespace-ownership.md) into the namespace lifecycle. Retain the broker and copies until a matching locked stop proof permits disposal; refuse generic home-write dispatch and preserve ambiguous ownership. Keep 8 GiB and F12a NO_GO.

- 2026-10-15: bound concurrent startup of the four synthetic finite-client resource-probe fixtures with a shared test slot. Require the malformed-protocol fixture to prove helper execution so a startup timeout cannot masquerade as protocol rejection. Preserve the production three-second probe deadline and resource limits.

- 2026-10-15: require [writer exclusion before private host-state disposal](docs/adr/0033-host-state-writer-exclusion.md). Retain exposed homes/program copies on ambiguous cleanup or async abandonment, reject group-only evidence, and keep filesystem obligations quarantined across restart. HostState on macOS now refuses group-only cleanup; 8 GiB and F12a NO_GO remain unchanged.

- 2026-10-13: bind [private host-state cleanup](docs/bench/host-state-cleanup-2026-10-13.md) to retained home/store identities. Refuse substituted or missing paths and changed modes, avoid Drop retries after explicit failure, and preserve independent program-copy cleanup. Keep 8 GiB and F12a NO_GO.

- 2026-10-11: bind [producer-owned finite-client startup](docs/bench/linux-owned-startup-2026-10-11/README.md) before review, including private installation state and SQLite location. Reject changed startup identities and prior owned v2/v3 proofs; preserve the 8 GiB limit and production admission refusal.

- 2026-10-11: integrate the accepted M4 report-cost correction. Invalid attempts retain their list/product costs in totals and cost-per-accepted-change ratios; unknown costs remain unknown. Add four regressions and record [the subsequent acceptance](docs/bench/m4-fix-integration-2026-10-11.md), preserving frozen trial evidence and its measurement limits.

### Documentation

- 2026-10-27: reconcile both READMEs with offline, pinned native, application/resume and finite-context evidence. Add a CLI-only build, an isolated temporary decision file, expected route output and guided-task clarification exit codes. Replace the obsolete unauthenticated `route-phase` smoke example with its current proof prerequisite. Separate the public core snapshot, current CI billing block, macOS 8 GiB admission refusal and unexecuted native cases from passing local checks. No model or native replay is launched by this documentation update.

- 2026-10-15: add a [shared autonomous handoff template](assets/prompts/autonomous-handoff.md) and extend the development handoff skill with resume revalidation of revisions, concurrent edits, evidence and current authority. Cover bounded rendering and changed-material recovery refusal; no provider trial or host activation is implied.

- 2026-10-11: add [copied-client Linux qualification](docs/bench/linux-copied-client-2026-10-11/README.md) using the existing producer, pinned real Codex, Landlock/seccomp and an external namespace owner at unchanged 8 GiB. Preserve protected-copy, broker and detached-child observations, lifecycle receipts and negative evidence tests; production broker-only execution remains refused and F12a stays NO_GO.

- 2026-10-11: test the [real resource helper in Linux isolation](docs/bench/linux-helper-memory-2026-10-11/README.md) with the unchanged 8 GiB bound. Retain an offline locked build, direct/fork/exec allocation refusal, four supervised cleanup cases and negative evidence tests. Product sources and native admission remain unchanged; F12a stays NO_GO.

- 2026-10-11: retain the [strict 8 GiB startup follow-up](docs/bench/macos-strict-memory-startup-2026-10-11/README.md). Baseline/private/avoid/baseline loader controls all refuse the exact bound. The measured no-access region matches pinned XNU GPU-carveout geometry; installed-kernel attribution remains UNKNOWN. No bound, production environment or admission rule is changed.

- 2026-10-11: test a [macOS physical-footprint observer](docs/bench/macos-memory-protection-2026-10-11/README.md) on one inert child. Five observer cases meet their oracles; the self-only physical-limit API is refused. Preserve measured overshoot, the initial collector failure, unchanged production defaults and F12a NO_GO. Propose the distinct monitoring contract in [ADR 0031](docs/adr/0031-macos-physical-memory-observation.md).

- 2026-10-11: publish a [minimal macOS memory diagnostic](docs/bench/macos-memory-followup-2026-10-11/README.md). Both a C fixture and the unchanged product helper refuse the exact 8 GiB address-space request outside the outer sandbox. Keep virtual reservations distinct from resident RAM; retain NO_GO and the unresolved memory-contract decision. Refresh both README status summaries and the execution plan.

- 2026-10-11: publish the [approved M4 v2 result](docs/bench/measurement-m4-v2-result-2026-10-11/README.md): all three single-response configurations complete with coherent host counters, totaling 156,434 tokens of the 300,000-token envelope. Router and Luna fixed produce identical code and each pass four public cases plus 17 existing tests; Sol fixed is rejected because its exact patch is inapplicable. Preserve all attempts, exact patch bytes and usage evidence. Human acceptance is pending; no savings, native qualification or production fix is claimed. The earlier proposal entry below is historical.

- 2026-10-11: publish the [M4 stop report](docs/bench/measurement-m4-result-2026-10-10/README.md): 279,563 host tokens spent on coordination, no worker assignment started, and no savings demonstrated. Prepare [M4 v2](docs/bench/measurement-m4-v2/README.md) as three single-response patch attempts with local verification, a proposed 300,000-token envelope and a tested offline admission ledger. Approval is pending; no v2 model call is launched.

- 2026-10-11: explain skill suggestions in both READMEs and the [skill selection guide](docs/skill-selection.md): explicit caller, metadata search, catalog/host/model compatibility, abstention and separate body preparation. Add Mermaid flowcharts and a synthetic offline CLI example; distinguish v1/v2 route retrieval from contextual v3 search and personal hooks.

- 2026-10-10: seal the [M4 assisted diagnostic proposal](docs/bench/measurement-m4/README.md) after #158 merged: one reproducible report-cost defect, three fixed configurations and a 600,000 host-token admission envelope. Record that Router selects the lightweight baseline, that the threshold is not an enforced in-flight cap, and that approval and live trace binding remain pending. No trial or task solution is launched.

- 2026-10-10: record the [M1–M3 measurement preparation](docs/bench/measurement-m123/README.md) after #157 merged. Preserve the distinction between assisted Codex comparison, native qualification and measured savings; real trials still require a sealed manifest and budget approval.

- 2026-10-10: retain the [B1b self-dogfood trial](docs/bench/self-dogfood-b1b-2026-10-10/README.md), including the sealed advisory routing inputs, requested Codex worker configuration, review corrections and local measurement limits. The unchanged catalog exposes only one eligible delegation model; no comparative savings or native execution qualification is claimed.

- 2026-10-08: document opt-in observation v2 in both README entry points, the guide, ADR 0025, JSON contracts and the current test plan. Keep historical v1 verification separate from the new per-attempt projection and retain the native admission and measurement limits.

- 2026-10-08: refresh the [current status](docs/bench/status-and-action-plan-2026-10-05.md) and [execution order](docs/bench/finalization-plan-2026-10-07.md#ordre-dexécution-à-partir-du-8-octobre) after PR #139 merged. Separate delivered observation and local diagnostics from the next dedicated Codex client qualification, parallel measurement work, useful-patch trial and later comparison. Link the prepared personal task; preserve local test scope, blocked remote CI and the remaining real-provider admission requirements.

- 2026-10-07: add the [passive observation guide](docs/run-observation.md) and [ADR 0025](docs/adr/0025-run-observation.md): F04a reads one bounded, redacted snapshot of an existing runtime store; native fields remain unknown, and F04b and the full timeline stay open. Index the [F03a diagnostic](docs/bench/physical-send-feasibility-2026-10-07/README.md), retaining its overall NO-GO and timeout limitation; reconcile the six issue updates without closing them.

- 2026-10-07: add the [finalization plan](docs/bench/finalization-plan-2026-10-07.md) with dependency-aware delivery units, personal-trial measurements, release gates and a disposition for every open issue. Link the current plan from both READMEs, documentation indexes and the bench; no native activation or publication is implied.

- 2026-10-07: retain the [two-pair native build investigation](docs/bench/reproducibility-investigation-2026-10-07.md). Four historical-source builds match exactly; the original mismatch remains unexplained and no reproducibility fix is claimed.

- 2026-10-07: record [ADR 0023](docs/adr/0023-owned-task-entry.md), the early NO-GO for unmodified direct app-server and ACP under the physical-send contract, pinned schema/source evidence and an independent broker diagnostic frontier. No native activation or complete behavioral parity is claimed.

- 2026-10-07: document pinned Git Cargo installation and the complete two-binary Homebrew channel, standalone fixture smoke checks, scoped removal and [current distribution qualification](docs/bench/distribution-qualification-2026-10-07.md). The earlier core-only trial remains historical; no public tap, crates.io package or release asset is announced.

- 2026-10-07: add the [experimental offline onboarding](docs/experimental-release.md), with a reproducible routing example, explicit synthetic-fixture provenance and separate host-integration limits. The source-available candidate retains FSL-1.1-ALv2; this documentation does not publish the repository or establish daily-use savings.

- 2026-10-05: add a calibration v2 preparation protocol and incomplete manifest template, linked from the documentation indexes and bench playbook. No real campaign is authorized by these documents.

### Breaking

- Binary recipe, observations and run report advance to v2 with both `agent-router` and `router-sandbox-helper` hashes. Release attestation uses `agent-router-release-v2` and its matching signature domain, requires exact CLI features `claude` and `codex`, and refuses old v1 or single-binary artifacts. Rebuild and externally re-sign rather than relabel an old archive.

- The local Homebrew formula installs both binaries, refuses OS/CPU mismatches and tests synthetic route/explain plus helper argument refusal. The release verifier can render an exact canonical GitHub HTTPS archive URL without requesting or publishing that asset.

- `feedback report` now emits schema version 3 with per-run evidence and attempt cost coverage; `feedback summary` emits version 2. Historical report versions 1/2 and summary version 1 remain valid. Hash domains follow these output versions. Runtime and external native evidence remain explicitly unknown.

### Fixed

- Verified patch publication refuses repositories that could fetch missing Git objects implicitly, pre-existing symbolic result refs and unsupported or oversized patch inputs before applying them. Publication rechecks current capability and configuration bindings at its effect boundary; the result remains a dedicated Git revision, not a user-file rewrite or human acceptance.

- The local app-server diagnostic verifies descendant termination after signalling its process group. Closed output pipes and an exited leader no longer suffice; Linux live or unreadable descendants retain a bounded cleanup failure.

- The local API's test-only server helper now shuts down and joins its accept loop when the client panics, then propagates the original panic. A bounded regression test covers the previously stranded test loop; production request handling is unchanged.

- Binary packaging persists a private JSON report for each completed build before comparing hashes. The qualification retains an initial refused mismatch and a later matching pair; the initial cause remains `UNKNOWN`, with no general reproducibility fix claimed.

- Local release attestation accepts real multiline Cargo/Rust compiler version observations while validating the complete bounded output and retaining its hash. The manifest keeps a single-line version label. Regression tests preserve refusal of private paths and invalid controls; the [release qualification](docs/bench/release-qualification-2026-10-07.md) records the real-archive result and Homebrew limit.

- Feedback pricing retains distinct recorded attempts while deduplicating their snapshots. Missing ordinals, ambiguous legacy retries or conflicting usage keep the complete total unknown, with a separate known subtotal. This does not establish complete task cost across escalations or dispatches without feedback.

- The native integration diagnostic now counts refused HTTP requests and connections without a request. Its negative control requires the exact expected RPC error and zero provider contacts; historical probe results remain available.

- Codex execution usage preserves a declared `cache_write_input_tokens` count, including zero. Missing, null or invalid counts stay unknown; input totals are not incremented again.

### Breaking

- Non-unknown host capability claims now require an authenticated proof verifier. A handwritten `host_runtime` source no longer passes shared snapshot validation. Proof-consuming phase receipts use schema 5 and include compact evidence metadata; exported replay without its proof store reports `unverified` and grants no execution authority.

- Native Codex and Claude execute a verified private copy of the approved entry file per attempt, outside writable host state. Approval format v7 requires a new preview; other adapters, interpreters, modules and sandbox/helper binaries retain their existing boundaries.

- Native Codex configuration rejects shebang launchers such as `codex.js` with `runtime.program.script_unsupported` (exit 2), on macOS and Linux. Configure the canonical native binary path; no Node lookup or PATH expansion is performed.

- The macOS Codex sandbox reads the `com.openai.codex` preference domain and shared memory named `apple.cfprefs.*`. Approval format v6 binds this permission change; v1-v5 approvals require a new preview. No preference writes or Linux profile change is added.

- Native Codex and Claude runs use disposable private host state. Configured `CODEX_HOME` and `CLAUDE_CONFIG_DIR` are refused; OAuth state is never copied. Approval format v5 requires a fresh preview for the API-key-only bootstrap and host-state grants.

- **BREAKING:** `prepare` no longer reports `prepare.invalid_or_denied` or `prepare.final_input.invalid_or_denied`. The assembly step returns one fixed code per failure class: `prepare.decision.authority_unavailable`, `prepare.decision.authority_required`, `prepare.decision.context`, `prepare.decision.abstained`, `prepare.decision.stale`, `prepare.decision.serialization` (exit 4), `prepare.workflow.invalid`, `prepare.route.invalid`, `prepare.retrieval.invalid`, `prepare.adapter.invalid`, `prepare.snapshot.invalid_or_stale`, `prepare.route.abstained`, `prepare.binding.mismatch`, `prepare.input.limit` and `prepare.encoding.json` (exit 4). All other codes exit 2. Scripts that matched the old codes must match the new list, which is in `docs/cli-output.md`.
- **BREAKING:** The Claude stream probe proves the model from root assistant `message.model` values only. The `init` model is a label: it is no longer required among observed models and never enters `supported_models`. A stream whose `init` announces an alias while the assistant message carries a dated id is now accepted and lists only the dated id; a stream with no root assistant model still fails with `model not observed`. No alias or date suffix is resolved, so a candidate must name the dated id. A consumer must not assume `init` and `supported_models` agree.

### Added

- 2026-10-11: accept complete v3 observations in `eval attempt-correlation`, validating bounded timing rows and their attempt/event bindings before the unchanged B1 projection. Keep v2 support, explicit unknowns and the original v3 export; do not add a duration aggregate or infer provider usage. See the [correlation guide](docs/attempt-correlation.md).

- 2026-10-11: add a reviewed-resource preflight for the owned finite-client helper copy, preserving exact limits and source/copy freshness checks. Publish [the F12a resource stop](docs/bench/finite-client-qualification-2026-10-11/README.md) and [independent macOS component evidence](docs/bench/macos-component-qualification-2026-10-11/README.md); the 8 GiB request remains refused and native admission stays NO_GO. Test historical M3 fixtures against their declared Git base while retaining current report regressions and the initial failed run.

- 2026-10-11: retain reviewed finite-client asset copies and identity-bound preparation previews (PR #163, ADR 0029). Independent post-fix review and local macOS/Linux checks support preparation-only integration; copied native launch composition remains F12a NO_GO. See the [review receipt](docs/bench/verification-finite-client-assets-review-2026-10-11.json).

- 2026-10-11: add opt-in `observe --schema-version 3` with qualified local supervisor capture durations. Persist a bounded timing record atomically with its exact attempt evidence; missing legacy records remain unknown. Preserve v1/v2 formats and native/provider duration unknowns. See [ADR 0030](docs/adr/0030-qualified-local-capture-timing.md); broader phase, cleanup and end-to-end timing under #117 remains open.

- 2026-10-10: add [measurement preparation M1–M3](docs/bench/measurement-m123/README.md): a separate Codex campaign catalog, a bounded importer for retained host usage exports, and an 18-assignment fake-only comparison rehearsal using the existing accepted-change calculator. Register their Python suites in the local quality runner. Costs and overlapping usage remain unknown; no real campaign or native authority is enabled.

- 2026-10-10: add `eval attempt-correlation` with direct B1 input and complete `observe --schema-version 2 --json` projection modes. Bounded strict inputs retain missing physical claims as unknown, refuse identity collisions and keep the report `supplied_unverified`. No provider, runtime-store access, usage collection or execution-authority change. See the [CLI guide](docs/attempt-correlation.md).

- 2026-10-10: add `router_feedback::attempt_correlation` v1, an offline computation over supplied evidence (#120, F06a minimal correlation). It joins v2 attempt keys to physical observation keys `(authority, physical)` and refuses conflicting observations of one key, claims to absent attempts, physical keys under the runtime authority and attempt shapes v2 never emits. A repeated identical observation counts once; distinct keys sharing an external request id stay two calls. An attempt with no claimed call reports `physical_sends: unknown`, never zero. The report is `supplied_unverified`: snapshot, runtime authority and revision are not re-verified, usage, duration, thread and turn are not joined, and `observed_tokens`/`observed_cost_microusd` are not read. No runtime, `router-types`, journal or schema change; the CLI command and observation projection were deferred to the B1b entry above. Design notes: [measurement binding contract](docs/superpowers/plans/2026-10-10-measurement-binding-contract.md). The secret scan excludes only the exact synthetic run and attempt digest values.

- 2026-10-10: the loopback provider tests check the meaning of the request the fake upstream received, for OpenAI Responses and Anthropic Messages (#152). Model, effort, token ceiling (distinct from `max_output_bytes`), streaming, storage, role, exact root keys and a hand-written multi-line Unicode prompt with one instruction are compared with the authorized request. A verifier test corrupts each covered field of a really received body and expects that field to be named. See [received request semantics](docs/provider-transport.md#received-request-semantics). Native Codex client compatibility and real provider behavior are not verified; images and conversation state are not representable in `ExecutionRequest`.

- `observe --schema-version 2` adds bounded per-attempt identities, requested model/effort, supervisor termination/exit code and source hashes from the existing passive snapshot. Missing outcomes stay visible; incomplete capture preserves both output-limit and reader-deadline causes. Default and explicit v1 output remain byte-compatible. Native execution, usage, duration and objective remain unknown; the published schema supports both versions.

- Add an explicit native supervision diagnostic that records broker-only refusal, finite-input behavior and OS/resource limits without a model turn. Reconcile its cleanup tests with the stronger publication-hardening stop contract; F12a remains NO_GO. See the [diagnostic and limits](docs/bench/owned-supervision-feasibility-2026-10-08/README.md).


- `artifacts review-publication`, `check-publication-review`, `publish` and `publication-status` expose approval-bound verified patch revisions through the existing runtime. The simulated useful correction and one-shot publication are described in [ADR 0027](docs/adr/0027-verified-patch-publication.md). Native composition, direct multi-file working-copy safety and real-provider admission remain separate qualifications.

- Dedicated Codex client diagnostic with task/thread/turn/model/effort binding, strict bounded JSON, refusal of permission callbacks and reroutes, broker request validation and controlled cancellation. Three local native scenarios qualify the simulated entry under [ADR 0026](docs/adr/0026-owned-client-simulated-entry.md); full ACP comparison, real-provider and OS admission remain open. The local runner now includes the client, physical-send and startup-outage unit suites without implicitly launching native Codex.

- `schema run-observation` publishes the existing v1 passive observation shape, including explicit unknown fields and finite bounds. The shared schema/version registry lists it; real CLI output and hostile mutations exercise the contract. No runtime output, native evidence or execution authority changes.

- `observe --store ROOT --run-id ID [--json]` reads a coherent passive run projection from an existing runtime store. Human output shows the last 20 state/sequence references; JSON keeps the complete bounded snapshot. Missing stores are not created; no recovery, migration, execution or permit release occurs, although SQLite may coordinate WAL/SHM. Native model/effort, outcomes, timing and liveness remain unknown.

- `eval accepted-changes --input FILE --json` adds a standalone offline schema for exact revision acceptance, revocation and cost frontiers. All assignments and physical work remain visible, duplicate observations count once, and incomplete costs retain null totals. Existing feedback formats and stores are unchanged; supplied evidence is not authenticated and no native usage gain is claimed.

- Explicit local `capability attest` and `capability revoke` commands authenticate operator declarations without executing a host. Snapshot schema 2 keeps these references separate from UNKNOWN capabilities; policy schema 3 requires explicit capability opt-in and consuming receipts use schema 6. Network attestation remains refused pending provider-egress admission. The capability store migrates atomically only on explicit issuance, and legacy wire formats remain compatible.

- ADR 0021 batch 6 adds bounded, append-only MAC capability records in the private runtime store. `inspect`, `route-phase`, catalog/asset and retrieval commands accept `--store` with `--execution-config`; generated-plan nodes take the equivalent manifest pair and coordinator waves validate each step against their private runtime proof store; readers never create the proof database or launch a host. Runtime dispatch rechecks live proof validity after version probing, while historical reopen uses its recorded decision clock and sequence horizon. Synthetic fixtures validate the plumbing; this adds no production canary issuer and establishes no real host capability.

- `assets seal --kind contracts|availability --document FILE (--catalog FILE | --host-snapshot FILE) --json` prints a sealed contracts or availability document and its `content_hash`. It writes nothing, edits no manifest and approves nothing: the operator pins the hash independently in the asset-authority manifest. New codes: `assets.seal.input_required`, `assets.seal.document_invalid`.
- `agent-router feedback summary`: one global total over every group of `feedback report` (same snapshot and classification), with the accepted rate and its Jeffreys interval, computed cost and cost per accepted change (null with a reason while any run is unpriced), time to acceptance p50 and p90, UNKNOWN counts and `attribution: not_established`. Human view by default, `--json` for the versioned result.
- `agent-router schema <name>` and `schema --list`: hand-written JSON Schemas (draft 2020-12) embedded in the binary for `route-decision`, `feedback-report`, `feedback-summary`, `error` and `version`. No schema library was added.
- `agent-router version --json`: crate version, target triple, enabled features and the `schema_version` values supported per output contract. `--version` is unchanged.
- `agent-router completions <bash|zsh|fish>`: completion scripts generated with `clap_complete` 4.6.9 (clap project, `MIT OR Apache-2.0`, no dependency beyond `clap`), recorded in the license inventory produced by `scripts/package-core.py`.

## [0.0.1] - 2026-09-30

### Breaking

- **BREAKING:** The CLI exits with distinct classes instead of folding most failures into 2: 2 invalid input or refusal (default), 3 valid but not final (unchanged), 4 internal (`route.internal`, `*.storage`, `*.json`, including an unreadable host output line), 5 transient contention (`*.busy`, `*.locked`; SQLite BUSY or LOCKED now surface as `runtime.busy` or `coordinator.busy`), 6 outcome unknown, inspect first (`backend_store.published_durability_unknown`, `runtime.cleanup.unknown`, `runtime.approval_key.published_durability_unknown`), 7 integrity (`*.integrity`, `*.storage_corrupt`, `policy.store.invalid`, `feedback.policy.signature`, `assets.review.trust_mismatch`, `backend_store.anchor`, `feedback.store.invalid`), 130 interrupted. Scripts must handle 4 to 7: retry on 5, inspect before retrying on 6, stop and investigate on 7. The table is in `docs/cli-output.md` and `docs/reference/json-contracts.md`. (#75)
- **BREAKING:** Approval digests move to v4 and bind the values of the environment passed to the host: `HOME`, `CODEX_HOME`, `CLAUDE_CONFIG_DIR` and `SSL_CERT_FILE` by value, every other allowed name (API keys included) by HMAC-SHA256 with a random 32-byte key kept in the runtime store (`approval.key`, created once, mode 0600, never replaced). Changing a bound value after approval refuses the launch. Approvals of versions 1 to 3 are no longer valid, and deleting or replacing `approval.key` voids pending approvals: preview again and approve the new digest. (#75)
- **BREAKING:** `explain` refuses a decision whose `schema_version` is not `"1"` (`decision.schema.unsupported`); an execution definition naming both a policy file and a policy store is refused (`policy.composition.denied`) instead of ignoring the store; an empty or oversized trusted key set reports `feedback.invalid` instead of `feedback.policy.signature`; library codes are aligned with the CLI (`runtime.cleanup.unknown`, `coordinator.json`); a second `agent-router serve` on a locked state directory exits 5 instead of 2. (#75)
- **BREAKING:** The runtime doctor report (`doctor --runtime-root`) is `schema_version` 2. Over the 4 MiB inspection cap it returns a partial report with `overall` unknown and exit 3, instead of `doctor.input.limit` with exit 2 and no report: `partial_reason: database_exceeds_inspection_limit`, `schema_layout: not_inspected`, `journal_integrity: unknown`, and `database`, `storage_schema_version`, `counts` and `leases` null. A complete report keeps every v1 field with the same meaning; a v1 consumer must accept the nullable fields and new values. (#78)
- **BREAKING:** With `--json` anywhere before `--`, every error, parse errors included, is one line on stderr, `{"schema_version":1,"error":"<code>"}`, with the same exit status; scripts that parsed `error: <code>` under `--json` must parse JSON. The local API error body uses the same field order (it sorted keys before). (#82)
- **BREAKING:** `run --retry` is a read-only preview that persists nothing and prints the digest to approve; `run --retry --approve <digest>` performs the retry and refuses with no write if the run changed since the preview. A plain `run --approve` on a failed or timed-out run is refused with `runtime.retry.use_retry_approve`. (#67)
- **BREAKING:** Every command exits 4 with `route.internal` when writing its result to stdout fails (for example `| head`), instead of panicking with exit 101. (#67)
- **BREAKING:** The unsigned catalog document, `ModelSpec`, `SkillSpec`, `RouteRequest`, `TaskContext`, `HostSnapshot`, `SkillCandidate`, `EffectiveRestrictions` and the BM25 candidate document reject unknown keys (`deny_unknown_fields`); a per-candidate `path` stays accepted and ignored. Unsigned catalogs also apply the signed label and text rules (ids in `[A-Za-z0-9-_.:/]`, no control or bidirectional characters, ids and version up to 128 bytes, source 512, description 8192). (#64)
- **BREAKING:** `public_source` refuses loopback, private, link-local, `0/8`, `100.64/10`, multicast, `localhost` and `*.local` literal hosts, integer or hexadecimal address spellings, and bare identifiers that do not start and end with a letter or digit; signed manifests that used such a source must be re-sealed and re-signed. DNS names resolving to private ranges are not detected. Importer report paths escape control and bidirectional characters and backslashes. (#64)
- **BREAKING:** Signed catalogs whose provenance source is `owner/repo`, `scheme:id` or a local path are invalid. A source must be a lowercase `https://` URL without credentials, query, fragment or dot segments, or a bare identifier without `/` or `:`. Re-seal and re-sign a catalog with a refused source. (#46)
- **BREAKING:** The catalog store prunes history behind a sealed `anchor` instead of dead-ending at 128 events (ADR 0017). A checkpoint older than the retained window, genesis included once pruned, is refused with `Conflict`, so an operator must advance the external checkpoint at least once per 128 changes. `StoreError::Io` and `StoreError::Path` carry the operation and errno. (#63)
- **BREAKING:** Promotion blocks a regression on any metric, even one the criteria do not list; only an explicit `maximum_regression_micros` waives it. (#68)
- **BREAKING:** Execution scopes with an empty, `.` or `..` segment are refused with `Invalid("scope")`, and a workflow whose summed producer output bounds exceed the consumer's `max_input_bytes` is refused with `Invalid("input bytes")`. (#62)
- **BREAKING:** The runtime admission registry moves to schema version 3 through an explicit migration; an older binary on a v3 registry fails closed. A persisted `writer_locks` row containing `..` makes every new writer lock fail with `Integrity("writer lock workspace")`. (#65)
- **BREAKING:** New serialized `RunFailure::Unclassified` (`unclassified`), non-retryable and mapped to `Unknown` feedback; an older binary cannot read it. (#66)

### Added

Routing, policy and catalogs

- Validated routing and offline evaluation foundation: passive host probing with explicit snapshots, provenance-bearing catalogs and aliases, local BM25 metadata retrieval, immutable phase routing with receipts, and replay and shadow evaluation. (#14)
- Contextual retrieval and evidence-aware task handling, with risk floors and human-readable CLI output. (#20)
- Validation of generated plans and an Omnigent routing bridge. (#21)
- Approved standalone escalation from the CLI. (#22)
- Escalation of coordinated workflow attempts in the runtime. (#25)
- Persistent storage of approved current signed catalogs. (#23)
- Enforcement of signed catalog constraints before scoring. (#27)
- Revalidation of signed catalog authority around preparation assembly. (#31)
- Inert importer that turns a local directory of Markdown definitions into an unsigned candidate catalog manifest. Library only: it signs nothing, writes nothing to the catalog store and activates nothing. (#47)
- Local ranking from caller-supplied vectors. (#51)
- Opt-in advisory decision cache in a new `router-advisory-cache` library. Library only, no CLI wiring: it stores authenticated backend proposals and never becomes authority. (#50)
- Review-edge restriction to distinct declared providers, as a pure function in `router-policy`. Library only. (#53)
- `public_source` is public in `router-catalog`, so the importer shares the signed verifier's provenance check. Retrieval queries accept at most 8 distinct quoted phrases (`Limit("query phrases")`). (#64)
- `StoreError::PublishedDurabilityUnknown` in the catalog store and `backend_store.published_durability_unknown` in the backend store, returned when the directory fsync fails after the publishing rename; do not retry blindly. The catalog store `create` resumes after an interruption. (#63, #68)

Execution, workflows and runtime

- Approved isolated execution with private artifacts. (#15)
- Coordination of approved workflow steps with process cleanup proof. (#16)
- Execution of signed backend decisions over pinned optional host transports. (#19)
- Model-proposed plan review without approval. Library only, no CLI entry point. (#55)
- Typed structured validation contracts in a new `router-validation` crate. Library only. (#52)
- Typed multimodal input and JSON output contracts in `router-asset-contracts`. (#56)
- Inert validation of adapter descriptors in `router-adapter-api`; `activation` must be `none`. (#54)
- Supervised loopback provider transport in `router-bridge-contract`, behind the default-off `loopback-transport` feature ([ADR 0014](docs/adr/0014-loopback-provider-transport.md)). Library only: not wired into the CLI or the runtime, no TLS, no credential broker, no real provider canary; supported on single-user hosts only. (#58, #71)
- `probe_dns_resolution()` for the Seatbelt sandbox, run only on explicit call; `network:false` is documented as not proving the absence of DNS or LaunchServices channels. Bubblewrap remounts a `.git` at a writable scope root read-only. (#66)
- Journal events `attempt.lease_orphan_reclaimed` and `admission.release_failed`. (#73)
- `runtime.workspace.nested_git`: a produced worktree with any `.git` entry other than the root's own is refused before the first host `git` command. (#79)

CLI and integrations

- Route-only local API, available through `agent-router serve` only when built with `--features local-api`. It cannot execute, record feedback, activate a backend or read the catalog store. (#48)
- Read-only `doctor` inspection of coherent owned SQLite snapshots. (#26)
- Standard sidecar client with bounded ranking and consented exports. Optional, absent from the default build. (#28)
- Cross-host Rust project tooling for Codex and Claude Code development. (#13)
- `agent-router eval tradeoffs` compares cohort quality and cost. Descriptive only. (#44)
- Integration candidate combining guided task intake and export, `doctor` inspection of runtime storage without recovery, shared persistent admission quotas, shared conservative session budgets, cohort cost budget and calibration metrics, publisher policy read guards and reproducible local native binary exports. (#43)
- `strict_json_limited(bytes, limit)` in `router-adapter-api`; `audit verify` accepts a valid 5 MiB bundle. A CI step checks that no `local-api` command exists in the default build. (#67)
- `DoctorError::DatabaseTooLarge` (`doctor.database.too_large`). (#78)
- Usable CLI: a usage error keeps `error: cli.invalid` as its first line, then the parser's indented explanation and `Run 'agent-router <command> --help' for usage.`; every subcommand and common option has a help text, with examples for `route`, `explain`, `plan`, `run` and `doctor`; the human view starts with a summary (status, selection or abstention reason, approval digest) and groups hashes at the end. `--json` output is unchanged. In text mode the explanation quotes the offending argument as typed. (#82)

Release and supply chain

- Verifiable local release recipe: `scripts/release-local.py` binds source and binary archives to a manifest, verifies an externally produced signature and renders a Homebrew formula. It never generates a key, signs, publishes or installs. (#49)
- CI verification of complete dependency license evidence for distribution exports. (#29)
- The workspace version is `0.0.1`, set once in `[workspace.package]` and inherited by every crate.

### Changed

- Performance: the runtime owner verifies only the new tail of its append-only event chain instead of replaying it on every register, plan-pin check and escalation (ADR 0018); on one macOS machine, release build, 100 `verify_plan_pin` calls at 100 000 events went from 11.5 s to 2.4 ms, then 1.2 ms in a second measurement. Opening the store, observers and `verify_integrity` still replay the whole chain, and a full replay must extend the remembered trust point. A rewrite of an old row by a same-UID process during the owner's lifetime is found at the next open or `verify_integrity`. (#81)
- Performance, coordinator: a sealed workflow definition is validated once per wave instead of on every 20 ms tick (55 validations during a one-second wave before, 1 after); `request_control` no longer holds the coordinator write lock while it observes the runtime; cancellation visits every run and returns the first error. (#76)
- Performance, shared admission: waiting tickets compare a cached policy fingerprint, decide on a read transaction first and back off 20 to 100 ms; a hand-off between waiters or a cancellation can be observed up to 100 ms plus one poll later (20 ms before). (#77)
- Backend store: `review` refuses what `apply` would refuse, and every activation keeps room for the rollback that must revoke it; the snapshot format is unchanged. (#74)
- Runtime admission retention: released tickets beyond the 512 most recent are pruned inside `enqueue`, committed reservations are folded into per-session totals first, and `MAX_TICKETS` bounds live tickets. The budget event journal keeps its lifetime cap of 16384. (#65)
- Runtime output handling: an exited process whose output reader did not finish ends `Failed`/`unclassified`, is not decoded, and its retained artifacts are marked `truncated`. (#66)
- Backend store promotions are not pruned; the promotion cap is 64 and the lifetime cap of 128 events remains until a signed checkpoint compaction (deferred, ADR 0017). (#68)
- Routing: a definite `Unsupported` capability is no longer hidden by an earlier `Unknown`; the below-execute exclusion allocates much less on large pools. (#62)
- Refactor with no intended behavior change: shared helpers replace duplicated code in stream parsers, digest checks, bidi checks and event lookups. (#70)
- Documentation: README sections fold into `<details>`, with infographics, a French `README.fr.md`, a "Why it exists" section and diagram, a full bilingual documentation index (`docs/README.md`, `docs/README.fr.md`), a French installation guide, a review grid for contributors, exit-class references in the guides, and ADR status lines aligned with the code. (#59, #60, #69, #71, #80)
- README redesigned, with a reproducible routing demo. (#18)
- Documentation shows the delivered sidecar, signed preparation and dependency gates. (#33)

### Fixed

- A signed catalog (8 MiB bound) or backend promotion document (16 MiB bound) larger than 4 MiB was rejected as `Invalid`, and a sealed catalog over 4 MiB could not be read back. (#72)
- Runtime state: an orphan lease file left by a crash no longer blocks a retry forever; `record_verification` is atomic and a conclusive record is never replaced; a failed admission release no longer discards the run outcome; a long-lived `Runtime` no longer hits `Limit` after 1024 standalone runs; recovery order is deterministic. The release-failure path has no test. (#73)
- Sandboxes: Seatbelt refuses a working directory or write path reached through a symbolic link, as Bubblewrap already did. (#79)
- Host adapter and loopback stream decoders decide a truncated tail by position (`bad\nbad` is a protocol error), and a stream ending in a space or a lone CR is not complete. (#61, #62)
- Loopback transport: linear redaction scan that observes the deadline and cancellation, bounded frames (256 KiB) and paths, provider failure events become `TransportError::ProviderFailed`, socket errors before any byte are `Io`, IPv6 scope ids refused. Decision client: a legacy entropy `confidence` no longer stands in for the answer probability, `Content-Length` takes digits only. (#61)
- Contracts: `ChangedPathsWithinScope` no longer accepts extra fields, duplicate keys inside validation values are refused, and quadratic duplicate and deprecation checks are linear. (#64)
- Claude probe and transport decoding ignore subagent events, so subagent models are no longer attributed to the root worker. (#62)
- Coordinator controls: a re-requested rejected control replays full validation; terminal steps settle pending controls and release material; one failing run no longer aborts the others. (#62)
- Runtime store: a refused budget dispatch is refunded, cancel is idempotent, writer locks compare normalized paths, storage diagnostics no longer refuse healthy stores. (#65)
- Process supervision: truncated output can no longer pass a check or a run, adapter classification errors no longer blame the model, `git diff --no-renames` scope-checks a rename's source path. (#66)
- CLI: `explain` and human output escape terminal control and format characters; documented read bounds are reachable. (#67)
- Evaluation and feedback: a full advisory cache sweeps expired entries instead of refusing forever; only unknown pricing yields an unknown cost; a reentrant export lock returns `Locked` instead of deadlocking. (#68)
- `xtask generate` recreates a missing owned file; a stale `fuzz/Cargo.lock` is refreshed. (#61, #62)
- Preparation authority and quarantine are retained until cleanup is proven, and probe cancellation is preserved during final output collection. (#30)
- Two environment-dependent workspace test failures. (#45)
- Test-only: stabilized historical expiry setup and native version cancellation diagnostics in runtime tests. (#17, #24)

### Security

- Environment-bound approvals: a displayed approval digest no longer lets anyone confirm a guessed API key offline. (#75)
- Nested `.git` written by a worker under Bubblewrap no longer reaches the host's `git add` and `git diff`, which run outside the sandbox; under Seatbelt a detached descendant is not proven terminated before those commands (documented). (#79)
- The event chain owner detects a self-consistent rewrite of its last verified row and a total truncation, which the previous full replay accepted. (#81)
- CI audit of locked dependencies against fresh RustSec data. (#32)

## Before the pull request workflow

The first commits landed directly on `main` before pull requests were used (2026-08-28 to 2026-08-30). They define the core design and plan, the deterministic routing contracts, catalog validation, hard routing constraints, a versioned BM25 candidate boundary, the `route` and `explain` commands, a deterministic routing fixture matrix, and bounds on routing input, catalog size and combined routing work. Individual commits are listed in the Git history.

[Unreleased]: https://github.com/FlorianBruniaux/agent-router/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/FlorianBruniaux/agent-router/tree/v0.0.1
