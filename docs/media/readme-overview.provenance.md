# Main README infographic

## Source and fact inventory

The English overview describes the public source at
[`e1343ff6086a3e7d1a83ba30598e2676d6ea467d`](https://github.com/FlorianBruniaux/agent-router/tree/e1343ff6086a3e7d1a83ba30598e2676d6ea467d).
It excludes unpublished work and open pull requests. The step numbers organize
the explanation, they are not performance measurements.

| Visible fact | Public owning source at that revision |
| --- | --- |
| The user supplies task, risk, budget, catalog and host facts. | [README: how a decision is made](../../README.md#how-a-decision-is-made), [advisory inputs](../advisory-route.md#1-describe-the-task). |
| Constraints precede scoring. Missing evidence stays UNKNOWN. No eligible plan can produce an explained refusal. | [Policy routing](../../crates/router-policy/src/route.rs), `Router::route_internal`, [phase eligibility](../../crates/router-policy/src/phases.rs), `evaluate`, and [advisory refusals](../advisory-route.md#4-read-the-result). The displayed filter combines the documented routing surfaces, not a claim that advisory mode enforces a runtime budget. |
| Model, effort and compatible skills are selected for plan, execute and verify. Exclusions and missing evidence are reported. | [Candidate construction](../../crates/router-policy/src/preset.rs), [policy routing](../../crates/router-policy/src/route.rs), [skill suggestions](../../README.md#how-skills-are-suggested). |
| Equal inputs, catalog and policy give the same deterministic receipt. Routing makes no provider call. | [Decision construction](../../crates/router-policy/src/route.rs), `Router::route_internal`, [offline routing](../../README.md#what-agent-router-is-and-what-it-is-not). This does not claim that a model response is deterministic. |
| Advice executes nothing. The user can follow it manually. | [Advisory route](../advisory-route.md). The backup script task comes from the [README example](../../README.md#get-advice-for-that-task), not a newly measured execution. |
| The separate optional supervised path requires approval of the exact digest, fresh evidence, a verified OS sandbox and native host permissions. | [Execution prerequisites](../../README.md#what-must-hold-before-anything-runs), [runtime approval](../../crates/router-runtime/src/lib.rs), `Runtime::approve_pending`. These are necessary prerequisites, not a complete installation recipe or a guarantee of admission on every host. |
| Approved phases use separate host processes. Writing runs use a Git worktree. Verification and preview precede application or discard. | [README sequence](../../README.md#why-it-exists), [runtime sequence](../../README.md#what-must-hold-before-anything-runs). |
| No general cost or quality gain is proven. Automatic daily use is unqualified. Native macOS admission remains blocked. | [Project status](../../README.md#project-status), [macOS admission limit](../bench/macos-memory-followup-2026-10-11/README.md). Sandbox implementation is distinct from native admission qualification. |

## Asset scope

Only the English main overview is refreshed. The previous English and French
overviews were opened before replacement. Their five-step routing explanation
and evidence boundaries informed the new content inventory. The English
overview now separates the optional supervised path more visibly.

The French overview, both English/French `readme-is-isnt` images and both
English/French `readme-features` images are retained. The demo, source frames
and Mermaid diagrams remain unchanged. No standalone vector source for the
replaced overview was present.

The art direction follows the approved DPR overview: ivory paper, graphite,
orange accents, paper cards, strong condensed headings and useful pencil
sketches. No DPR functional content is reused. The text-only CLI receives the
public brief, not local reference images, private files or host evidence.

## Generation

- Public prompt: [readme-overview.en.txt](prompts/readme-overview.en.txt).
- Provider model requested by the existing CLI: `gemini-3-pro-image`.
- Aspect requested: `3:2`. No explicit resolution override is supported by this CLI.
- Automatic ceiling: two calls for this visual.
- Official [standard image-output pricing](https://ai.google.dev/gemini-api/docs/pricing#gemini-3-pro-image), checked 2026-12-01: USD 0.134 per 1K/2K image, USD 0.24 per 4K image.
- Cost estimates exclude input, text/thinking and taxes. The CLI does not retain provider usage or billing metadata, so an image-output estimate is not verified billing.

## Responses and delivery

Exactly **two CLI calls** were made on 2026-12-01, each returning one final
image, with no request errors. No further paid call was made.

| Attempt | Retained prompt | Original response | Decision |
| --- | --- | --- | --- |
| 1 | [First brief](prompts/readme-overview.en.attempt-1.txt) | [Historical JPEG](history/readme-overview.attempt-1.jpg) | Not integrated. An extra `Prerequisites` heading and numbered sketch fell outside the closed text inventory. |
| 2 | [Final brief](prompts/readme-overview.en.txt) | [Published JPEG](readme-overview.jpg) | Accepted after visual review. The useful `Prerequisites` heading is explicitly in this brief. See the rendering note below. |

Both responses contain JPEG/JFIF bytes at **1264 × 848 pixels**, despite the
CLI's provisional `.png` filename. Each is stored with the matching `.jpg`
extension, with the original response bytes intact. There was no re-encoding,
cropping, upscaling or pixel editing. The delivered dimensions are native,
not an exact mathematical 3:2 ratio. Review-only downscaled copies are not
delivery assets.

| Asset | SHA-256 |
| --- | --- |
| First prompt | `d41f2c0d656abd8f2be3c80c8596c3539cbfa75414624f8cf88cb44d0d1a169c` |
| First response | `c02e1e0b51514c7d9978f21d352db12933a798f3299ac14522907cce697c4329` |
| Final prompt | `5ebe81e28858f7b28ba7ddb6ea864a0b61891423a86a7e3b4fe4774af18832c3` |
| Delivered response | `00f9473e9b426fbeb029f7606018e95af31f33a6b08ab863e1273e9d878b57c8` |

Estimated image-output cost: **2 × USD 0.134 = USD 0.268** cumulatively for
this visual, including the rejected response. Each call added USD 0.134 at the
published 1K/2K rate. This is separate from any provider invoice or billed
usage, neither of which was available. No other project in the larger batch
is counted here.

## Review and verification

The accepted response was opened at native size, at 1000 pixels wide and at
the README's 920-pixel display width. The body copy, all three phase rows,
prerequisites, example, limits and footer were read against the final brief.
The diagram has five directed connectors: describe to filter, eligible-only
filter to rank, rank to receipt, receipt to user choice, and conditional user
choice to supervised run. There is no replay loop or automatic execution
connector from manual advice. The source footer identifies this repository.

One nonblocking rendering deviation is retained explicitly: the ranking
sketch still adds small ordinal markers `1`, `2`, `3` despite the request for
unnumbered bars. They are illustrative ranks, not model counts, scores,
prices or measured results. All functional copy matches the closed inventory.
The second response was accepted for its readable content and correct flow,
with this cosmetic difference disclosed. This was an agent visual review,
not an independent human approval.

The CLI was built from the pinned public checkout with locked cached
dependencies. The documented offline route was run twice and returned
identical bytes. Its selected receipt contains plan, execute and verify,
each with model, effort and skills, plus exclusions and missing evidence.
`explain` succeeded. A copy of the synthetic request with an empty host model
pool returned an explained `no_route` receipt with exit code 3. These checks
make no host or provider call and do not qualify native execution, real model
availability or production gains.

The documentation checks cover new local references and anchors, image type
and hashes, private-path and credential markers, whitespace, SPDX coverage,
the Gitleaks worktree scan and development-harness parity. No Rust runtime
source changed. The full workspace Clippy/test matrix and native host runs
were not rerun for this media-only change. Harness parity establishes source
consistency, runtime activation remains UNKNOWN.
