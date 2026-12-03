# ANVILYN roadmap

ANVILYN is an independent, local-first Rust runtime for permission-controlled project understanding over MCP. The current release is a v0.1.0 candidate. Source pushes and native CI are authorized; public release, signing, tags, deployment and repository security-setting changes are not. Proposal status is separate from engineering acceptance and human release approval.

## Current foundation

Implemented: ten-tool read-only MCP ceiling, bounded project/context/search/Git inspection, untrusted skill metadata/owner installation, centralized policy and explanations, bounded nonexecuting policy simulation, structured Doctor diagnostics, private metadata audit and protected Windows audit ACLs. Native Linux/Windows downloaded candidates and hosted three-platform/MSRV checks have source-bound acceptance. See TASKS.md and the respective validation reports for exact commits, counts and limits.

P1.5 engineering acceptance passed at fec83ef2d67156e20a3158b81f0c14f9d631c229. Actual installed-client probes belong to c0388d9 and remain partial: Codex backend scenarios, Claude/OpenCode discovery, incomplete relay teardown scopes, Cursor unavailable and Gemini trust-policy blocked. Preview schemas and server CI do not establish named-client compatibility.

## Previous increment: P1.6 guided project understanding

Implemented with source-bound native acceptance at 88662da: safe client configuration previews, actionable onboard summaries backed by actual Doctor/policy checks, and a real no-model MCP project walkthrough. Existing source/runtime boundaries remain. See docs/ONBOARDING.md, examples/project-understanding/README.md and the P1.6 acceptance report for actual execution status; a planned test is not a passed check.

## Proposed product sequence

| Candidate | Developer outcome | Gate before claiming completion |
| --- | --- | --- |
| P1.7 task-focused context | Relevant bounded project sources with selection reasons, safe omissions and context receipts | Measured retrieval/output size, source attribution, budgets, stale-input handling and exclusion/redaction regression tests; no complete secret-detection claim |
| P1.8 audit resilience | Sustainable private audit retention, explicit rotation and safe recovery | Exact owner-authorized targets, history preservation, concurrency/crash/capacity tests and continued fail-closed behavior |
| P1.9 change review | Bounded read-only Git diff inspection and safer worktree support | Native confinement/path/Git-helper/linked-worktree tests without weakening current restrictions |
| P2.0 integration kit | Small documented Rust API, contract fixtures and maintained examples | Real consumers, deny-by-default examples, compile/native tests and version-support policy |
| P2.1 optional local dashboard | Accessible views of diagnostics, permissions and audit metadata | Reviewed local transport/access/data boundaries and real keyboard/nonvisual checks; CLI remains useful |
| Later controlled execution | Owner-approved bounded automation | Separate threat model/approval binding/OS isolation/cancellation/recovery design and native adversarial evidence before new authority |

These are proposals, not delivery or performance commitments. No dashboard, task-context selection, audit rotation, diff engine, stable SDK or executable workflow feature is implied implemented here. Performance targets follow representative baselines and developer trials. No mandatory cloud account/subscription/paywall for essential functionality or arbitrary-shell MCP tool is proposed.

## Parallel maintainer and compatibility work

Human decisions remain pending: private vulnerability reporting/recipients, conduct contact, effective branch policy, distribution/license/contribution review, publisher/provenance custody, independent assurance and intended-client acceptance. Settings changes require separate authorization. Broader client invocation/UI/reconnect/termination/platform testing remains scoped to real installed versions and permitted trust/authentication environments. See docs/MAINTAINER_DECISIONS.md and docs/CLIENT_VALIDATION.md.

## Detailed design references and historical evidence

ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md and ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md retain the detailed security/architecture proposals and historical measurements. Their dated baseline inventories are historical; current status is TASKS.md plus source-bound milestone reports. IMPLEMENTATION_PLAN.md records accepted execution increments; old results never validate newly changed source automatically.

## Selected increment: P1.7 task-focused context

Implemented CLI plan/verify selects bounded literal excerpts with line attribution, reasons, explicit omissions and sanitized-view receipts. Native acceptance is source-bound in ANVILYN_P1_7_TASK_CONTEXT_ACCEPTANCE_REPORT.md; implementing a check does not mean it passed. Current policy and mandatory audit remain authoritative. Proposed P1.8: audit resilience design with explicit owner-approved retention/recovery, evidence preservation and fail-closed regression tests. No automatic history deletion, execution grant, background service or new MCP tool is authorized by this roadmap. Investigate the original unexplained P1.6 Windows help capture before public release; human/client release gates remain separate.

## Selected increment: P1.8 audit resilience

Owner-only audit health and hash/consent-bound snapshot-before-reset recovery are implemented and under source-specific acceptance. History is preserved in private create-only evidence; no automatic deletion, retention purge, permission repair or generic write capability. Next proposed increment P1.9: an offline audit-evidence viewer/verification workflow across specifically selected snapshots and active history, preserving raw-data privacy and explicit authenticity limits. Human release/contact/client/license/publisher decisions remain separate.

P1.9 adds privacy-preserving offline verification of explicitly selected active audit history and recovery snapshots (`audit verify --active --archive LABEL --json`). It reuses private store permissions and bounded locks, never repairs/deletes or grants access, and reports metadata validity separately from local raw preservation. See CLI reference P1.9 and the source-bound P1.9 acceptance report; no authenticity/completeness or public-release approval is implied.
