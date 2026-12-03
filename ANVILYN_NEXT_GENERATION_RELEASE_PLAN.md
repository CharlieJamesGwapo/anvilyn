# ANVILYN next-generation release plan

2026-12-03, Asia/Manila. This plan extends the [Open-Source Excellence Roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md), without replacing working runtime components. Status labels describe source implementation; platform acceptance is separately bound to the exact revision in the [8C report](ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md). This continuation implements a small policy/DX increment, not every proposal. No stable-release, universal compatibility, accessibility certification or unique-market-position claim is made.

## Product vision and developer experience

Make local project capabilities understandable before an agent invokes them: install from reviewed source, inspect actual authority, explain a decision without executing it, connect a chosen MCP client and examine metadata-only audit outcomes. The runtime stays independent of model selection and commercial subscriptions. Plain English, structured output, bounded work and explicit authority are more valuable than a larger command catalog.

| User | Useful path today | Gap to address next |
| --- | --- | --- |
| Beginners/educators | Source-build, no-model security tutorial, basic inspection fixture | Simpler verified distribution and guided structured diagnostics |
| Rust/MCP/AI developers | Ten read-only tools, provider-independent STDIO, compile-tested policy example | Documented small SDK lifecycle and version-scoped client acceptance |
| Individual/local-model users | Deterministic local commands with no provider key | Optional integrations only after permission-bound adapter design |
| Startups/teams/security-conscious users | Project configuration, explicit tool grants, confinement, fixed audit schema | Response ownership, branch controls, policy review and artifact authenticity |
| Enterprise/research/automation users | Reproducible source checks and synthetic regression fixtures | No team identity, delegated policy, scheduling, workflow engine or enterprise support guarantee yet |

Current friction: source-only installation and Rust build prerequisites; `doctor` checks initialization rather than all external health; command output is JSON rather than an interactive UI; audit privacy depends on validated OS behavior; named-client evidence is narrow; no shared workflow/approval abstraction exists. Each gap needs a specific acceptance test, not a placeholder command.

## Feature inventory

| Area | Status | Actual behavior and limitation |
| --- | --- | --- |
| Runtime/model independence | Implemented | Local lifecycle, bounded invocation and no provider SDK/key requirement; clients choose models and data transfer |
| Policy | Implemented | Fixed ten-tool ceiling, explicit configured allowlist, read/Git flags and default deny for unknown/ungranted tools; not per-agent/time-bound/resource-grant delegation |
| Security Inspector | Implemented in this increment | `security inspect` reports actual configured tool decisions and fixed MCP write/network/shell absence; no audit creation or daemon/client probing |
| Policy Explainer | Implemented in this increment | `security explain OPERATION` uses the same evaluator as `authorize`; static reason code/text, no unknown-input echo; capability gate only, no resource simulation or approval |
| Doctor | Local structured implementation; native acceptance pending | PASS/WARN/FAIL findings with remedies, real initialization/shutdown and trusted Git candidate presence; no live advisory/provider/client probe |
| Filesystem/audit | Implemented; native acceptance separately tracked | Handle-relative confinement, exclusions and bounds; Unix modes, new Windows protected owner-only ACL helper; fixed metadata audit with locks/capacity, not tamper evidence/recovery |
| MCP | Implemented server; partial client acceptance | STDIO, tools/resource/prompt and legacy/current protocol regressions; no generic outbound multi-server gateway/HTTP transport |
| CLI/configuration | Partially implemented | Init/config show/status/inspection/context/skills/audit/start/MCP plus security; strict project TOML, no-overwrite init; no user-global/env override merge, schema migration or shell completion |
| Skills/extensions | Skills implemented; executable extensions deferred | Skills are untrusted data with owner-invoked copy/pinned Git import, never arbitrary native plugin execution |
| Playground | Partial building blocks | Safe inspection/denial tutorial and synthetic fixtures; no registered sample agents or execution simulator |
| Workflow Studio/engine | Planned | No declarative workflow execution, replay/history, schedule or visual editor yet |
| SDK | Partial | Current Rust crate APIs and compile-tested policy example exist; no stable extension/agent/provider SDK contract |
| Observability | Partial | Metadata-only audit and stderr tracing; no default telemetry, remote exporter or isolated resource accounting |
| Installation/distribution | Source installation implemented | Cargo path build/install; no published binary/package-manager/container distribution asserted |
| Accessibility/i18n | Partial | Plain JSON/static English, no mandatory colors, Unicode path tests; no screen-reader study, localization catalog or UI certification |
| Performance | Partial measured baseline | Four local process-latency cases and separate macOS maximum-RSS samples below; no isolated policy/audit/concurrency benchmark claim |
| Supply chain/community | Partial | Locked dependencies, strict audit, pinned workflows, notice inventory and docs/templates; human contacts/legal/signing and repository controls remain gates |

## Selected increment: actual policy inspection without execution

User problem: a denied request currently exposes a safe generic error but does not explain whether the tool is unknown, ungranted or disabled by a read/Git flag. Users cannot inspect these decisions without starting a runtime and writing audit state.

Solution: a serializable `CapabilityDecision { allowed, code, explanation }` in `anvilyn-policy`; `authorize` consumes the same evaluator. Existing decision ordering and safe denial error remain unchanged. CLI `security inspect` enumerates the known ceiling; `security explain OPERATION` returns one decision. Both load/validate configuration and retain policy root handles, but bypass runtime/audit initialization. No root path, raw unknown operation, secret or arbitrary project text appears in explanations.

Architecture: no new dependency, provider, transport, tool or authority. An explanation is not a grant and is not cached authorization. Real invocations still re-evaluate policy, validate arguments/resources, enforce limits and persist mandatory audit outcomes. A successful explanation exits0 even for denial; invalid config/I/O exits1 and CLI misuse exits2. Pretty JSON serves readable output; `--json` produces compact machine output with `schema_version=1`. Unknown names return `operation=null` rather than echoing arbitrary input. Unsupported agent registry, approval and plugin state is explicitly labeled unavailable.

Tests: an exhaustive known-tool/read/Git/grant decision matrix checks explanations against authorization and expected reason codes. Real process tests exercise allow/deny/unknown, invalid configuration, no secret echo, configuration preservation and absence of audit creation. A real tutorial configuration is exercised. The Rust policy example is included in all-target compilation. Existing MCP stdout and fail-closed tests remain required. Local acceptance passed91 Rust tests and75 tooling tests before the two benchmark-calibration tests were added; the complete tooling suite subsequently passed77 tests. Hosted final counts are recorded separately, not inferred here.

## Architecture proposal and security boundaries

Keep the current acyclic core/policy/context/skills/storage/audit/MCP/CLI structure, plus the narrow Windows SDK helper. Add optional modules only at tested boundaries:

- A versioned decision envelope can later carry agent/resource/budget/approval references, but the current boolean capability gate must remain honest about what it evaluates.
- A secret broker returns references and redacts at entry to logs/errors; it needs reviewed OS-store adapters and rotation/revocation semantics before provider credentials are introduced.
- A network broker must validate DNS resolution, destination addresses, redirects, TLS and proxies; a hostname allowlist alone is insufficient. No network tool is added now.
- Untrusted MCP adapters/plugins require manifests, requested authority, explicit trust decisions, bounded output/time, cancellation and audit integration. Do not load arbitrary native libraries into the trusted process.
- A future workflow engine validates a typed acyclic graph, bounded retries/budgets and exact approval binding before execution. GUI representation stays optional and consumes the same versioned model.

The [threat model](THREAT_MODEL.md) remains authoritative about same-user/admin attackers, malicious content, CI credentials and project substitution. Application policy is not an OS sandbox. Proposed sandbox backends require independent native proof and supported-system limits. Safe explanation text does not eliminate prompt injection or certify tool output as trusted.

## CLI improvement plan

| Priority/status | Problem and solution | Security/dependencies | Tests and acceptance |
| --- | --- | --- | --- |
| P0 implemented | Inspector/explainer clarify real configured capability decisions | Pure evaluator; no mutation or new dependency | Matrix/process/no-write/unknown-input tests pass; native acceptance required |
| P1 implemented (P1.1/P1.3) | Structured doctor findings: severity, fixed issue code, importance, actionable resolution and user-action flag | Diagnose only; no automatic repair, network probe or dependency-audit claim without actually running it | Broken config, unavailable audit, unsupported filesystem, optional integrations and sanitized errors; unchanged old fields or documented schema transition |
| P1 planned | Document CLI/output/error schemas and examples consistently | Keep stdout protocol-only in MCP; stderr diagnostics; no secret echoes | Snapshot semantic fields rather than cosmetic output; stable exit contract0/1/2 |
| P2 planned | Shell completion and clear help examples | Owner output generation only; justify optional clap completion dependency/features | Generated completion syntax and command-tree consistency on intended shells |
| P2 planned | Quiet mode and explicit noninteractive behavior | Never hide errors, required approval or security warnings | Redirected streams, no ANSI/TTY dependence, stdout/stderr separation |
| P3 deferred | Interactive setup/playground | No dangerous execution on opening examples; no false pending-approval state | Explicit preview/confirmation model after real capability approval support exists |

Do not add `run`, `permissions`, `tools` or `workflows` as aliases without a distinct implemented purpose. Preserve `start`/`mcp` and existing command output until a reviewed migration warrants change.

## Installation, upgrades and distribution

Current supported path: install Rust/rustup and platform linker prerequisites, then `cargo build --release --locked -p anvilyn-cli` or `cargo install --path crates/anvilyn-cli --locked` from this reviewed source. Declared Rust floor1.89 has real MSRV jobs; source-bound results are in the validation report. A standalone built binary does not require Rust at runtime. Git is optional except for Git inspection/import.

Offline: fetch the locked dependency graph in advance (`cargo fetch --locked`) and install required target/toolchain components; then use `cargo build --release --locked --offline -p anvilyn-cli`. A cache presence check is not an offline guarantee: test an isolated build with network unavailable before claiming fully offline installation. A separately reviewed vendor bundle is future work, not shipped now.

Upgrade: stop client-owned runtime processes, preserve owner-approved configuration/audit backups, compare changelog and source revision, rebuild, then run doctor and native acceptance. Legacy inherited Windows audit stores are refused without automatic ACL repair; follow [Windows audit security](docs/WINDOWS_AUDIT_SECURITY.md). No incompatible config migration is added here.

Uninstall: remove client launch configuration through its real client interface; `cargo uninstall anvilyn-cli` applies only to an actual Cargo installation. Source-built executables are owner-managed. Do not delete project configs, `.anvilyn` audit history, credentials or unrelated caches automatically. Specific manual deletion requires the owner's exact-target authorization.

Distribution proposals: approved GitHub binaries first after actual signing/provenance/notice decisions; then evaluate Homebrew/Scoop manifests against immutable hashes and native smoke tests. APT/container images require a real user need, lifecycle/update ownership and threat review. None is currently published or promised. Checksums establish integrity, not publisher identity. No public artifact upload, release, signing, tag or deployment is authorized by this plan.

## Working example catalog

| Audience/use case | Status and location | Validation/security |
| --- | --- | --- |
| Beginner/read-only inspection | Implemented: [basic fixture](examples/basic-project/README.md) | Manifest/context behavior and CLI tests; runtime writes private audit metadata |
| Security/permission explanation | Implemented: [security tutorial](examples/security-inspector/README.md) | Purpose/prerequisites/commands/expected outputs/security notes; actual allow/ungranted/unknown tests; no audit creation |
| Rust developer policy API | Implemented: [compile-tested example](crates/anvilyn-policy/examples/explain.rs) | All-target compilation and local execution; no model or tool invocation |
| MCP setup | Partial: [integration guide](docs/AGENT_INTEGRATION.md), [client evidence](docs/CLIENT_VALIDATION.md) | Config syntax and real STDIO tests; named clients retain version/binary/platform scope |
| Repository/code review | Partial: existing read-only inspect/tree/search/Git tools | No claim that this runs tests or changes files; helper/confinement limits documented |
| Test execution/document generation/write approval | Deferred | Needs process/write capabilities, exact approval and sandbox/budget design; no nonfunctional example |
| Scheduled/API/structured/multi-step automation | Deferred | No scheduler/network/workflow engine yet; implement prerequisites before tutorial |
| Shared team workflows/policies | Planned | No agent/team identity isolation currently; templates must not imply that an account policy is a team boundary |
| Malicious output/prompt-injection scenarios | Partial test fixtures, planned tutorial | Untrusted text cannot grant capabilities; synthetic content only; no claim that model obedience is guaranteed |

## SDK, extensions, configuration and providers

Current Rust APIs are pre1.0 implementation APIs, not a stable plugin ABI. Document the minimal policy/lifecycle surface before exposing agent/tool registration. An optional extension interface should specify versioned identity/publisher/permissions/config/output schemas and compatibility checks, with separate trusted-host and untrusted-worker processes when justified. Explicit registration must not bypass the central policy/audit/resource gate. Example native plugins remain deferred.

Configuration currently has strict project TOML and owner-selected `--config`; defaults are read-only and unknown fields fail. Do not silently add environment or project-over-global overrides. Before user/global/env layering, define provenance, precedence and an immutable upper security ceiling. Add a schema version before breaking formats; migration previews must preserve input, refuse overwrite and never expand authority automatically. Test conflicting layers, unknown future versions, secret references and malicious project config.

Runtime functionality works without a model. Model APIs belong in optional adapters/client applications, not a mandatory core dependency. Future provider abstractions need explicit network/secret policies, local/OpenAI-compatible endpoint validation, mock offline tests, request/response bounds, cancellation and redaction. No hosted provider, subscription, cost tracking or credential store is implemented now.

## MCP compatibility plan

Retain real legacy/current STDIO protocol tests, bounded lines, malformed/oversized frames, tool discovery/invocation/denial, resources/prompts, audit events, clean EOF/termination and stdout cleanliness. Every SDK/protocol change gets native Linux/macOS/Windows regression checks. Discovery count alone is insufficient; validate exact tool schemas/read-only annotations.

Existing Codex/Claude/OpenCode observations are historical and version scoped. Cursor, Gemini, broader interactive/model-selected operations and approval UIs remain unverified until actually tested. Fresh evidence must record client/version, OS, protocol/config, binary digest and exact connection/discovery/invocation/denial scope. HTTP transport and multi-server outbound gateways remain proposals requiring origin/auth/network/isolation policy; do not claim them from STDIO tests.

## Accessibility and internationalization

Use one English terminology source for capability, grant, denial, resource and approval; static policy reasons use plain language and stable machine codes. Keep useful explanations available without color, Unicode icons or a TTY. JSON remains automation friendly; test Unicode roots and content without lossy path assumptions. Audit timestamps are Unix UTC milliseconds today; human time-zone formatting is a future presentation decision, not a new audit-clock guarantee.

Localization-ready design should separate stable identifiers from human strings, support error interpolation without secret values and avoid concatenated sentence fragments. Translation files/frameworks remain deferred until real contributors and maintenance scope exist. Future UI must expose semantic controls, keyboard navigation, focus and nonvisual workflow representations; CLI plaintext and absence of a GUI do not constitute a WCAG or screen-reader certification. Conduct/security reporting contacts remain pending accountable humans.

## Measured performance baseline

Methodology: `python3 scripts/benchmark.py --binary target/release/anvilyn --iterations 20 --output work/m8c/dx-benchmark.json`. Actual hardware: Apple M1, arm64; macOS15.5/Darwin24.5.0; Python3.9.6; optimized Rust1.100.1 binary SHA-256 `63eda0100423ca2f6ece3200234047ac00ad69ad60ce749a506be7294820eeda`. This measured the dirty local DX snapshot based on dcbb3e8, not a remote release. The JSON binds the exact executable bytes.

Each case has two warmups and20 measured fresh-process executions against one synthetic32-file project with no Git/provider/network. Timing includes Python process spawn/wait, OS scheduling, runtime initialization where applicable and mandatory audit writes for doctor/inspect. stdout/stderr are discarded, environment is allowlisted and raw synthetic samples retained. `perf_counter_ns` measures supervised wall time; p95 is nearest-rank. Caches/scheduling are uncontrolled; these are observations, not thresholds or isolated in-process costs.

| Measured case | Median ms | p95 ms | Median maximum RSS MiB |
| --- | ---: | ---: | ---: |
| `--version` process startup | 5.981 | 6.665 | 1.953 |
| `--json security inspect` | 5.674 | 5.988 | 3.516 |
| `--json doctor` with existing private audit | 11.972 | 24.164 | 3.688 |
| `--json inspect` | 24.526 | 46.746 | 3.797 |

Maximum RSS was measured separately with `/usr/bin/time -l` on this same binary/host, five fresh-process samples per case and the same32-file synthetic layout. All20 commands exited0. The installed `getrusage(2)` manual specifies bytes on this OS; reported MiB divides by1048576. This OS measurement excludes the separate Python harness. Raw latency and RSS data are retained in docs/validation/2026-12-03/dx-benchmark.json and dx-memory.json. The portable latency script itself does not measure memory. Isolated policy/tool latency, audit throughput, workflow execution, concurrent workflows and provider costs are explicitly **unmeasured**. Workflow/provider cases cannot be benchmarked as implemented features. Add native Linux/Windows measurements and controlled repeated baselines before comparing platforms or setting regression budgets. Never remove audit durability, security checks or limits to meet a timing target. Benchmark calibration tests check real command execution, sample shape, invalid budgets and no overwrite, without timing assertions.

## Distinctive capability research

These ideas are opportunities, not claims of market uniqueness; several overlap common security/developer tools. Cost levels are relative design estimates, not measured overhead. Each feature must justify runtime authority and ownership.

| Idea / priority / status | Usefulness and feasibility | Security risk | Performance / maintenance / differentiation |
| --- | --- | --- | --- |
| Security Inspector/Policy Explainer P1 implemented | Understand actual authority before execution; fits existing evaluator | Overclaiming resource approval; scope explicitly limited | Small bounded ceiling; low ongoing cost; value is accurate local integration, not novel algorithm |
| Agent Permission Graph P3 planned | Text/visual authority map after agent identity exists | Leaking identities/resources or implying unimplemented isolation | Bounded graph cost; medium ownership; reuse policy envelope rather than separate truth |
| Workflow Replay P4 deferred | Debug deterministic pipelines after engine exists | Replaying secrets or side effects under stale authority | Storage/input capture cost high; safe reauthorization is essential |
| Policy Simulation P1.2 implemented; native accepted atc38cb76 | Preview bounded capability requests against existing policy without execution or grants | Confusing simulation with execution/approval; schema rejects arguments and claimed approval | Reuses the actual evaluator; resource/workflow/configuration-change simulation remains deferred |
| Security Diff P2 planned | Review config/grant changes before adoption | Leaking secret config or hiding expanded authority | Linear bounded compare; medium schema/migration maintenance |
| Local Agent Registry P3 deferred | Discover explicit local identities/launches | Ambient discovery, trust or authority inheritance | Index/cache lifecycle medium; requires real identity model |
| Capability Marketplace Format P3 deferred | Share data-only templates | Untrusted template self-grants, publisher spoofing | Schema/version cost medium; no auto-install/execute authority |
| Project Trust Profiles P2 planned | Explain different project threat assumptions | Profiles silently broadening permissions | Low evaluation cost, high safe-default/documentation responsibility |
| Agent Budget Manager P1 planned | Bound calls/time/process/network/model spend | Claiming hard memory/cost caps that are not enforceable | Accounting overhead medium; OS/provider enforcement differs |
| Secret Exposure Scanner P2 planned | Detect common accidental context/log leaks | False-negative safety claims or exposing matched secret | Bounded scan cost; high rule maintenance; complementary to fixed-schema audit |
| MCP Security Gateway P3 deferred | Apply policy between untrusted servers/agents | Confused deputy, SSRF, credential forwarding and cross-server authority | Output/time accounting medium/high; substantial protocol/security ownership |
| Offline Workflow Mode P3 deferred | No-model deterministic automation | Offline claim despite hidden dependency/network access | Needs real engine and isolation tests; current local CLI already works without a model |
| Reproducible Workflow Packages P3 deferred | Share validated workflow/dependency state | Supply-chain substitution and stale approval | Packaging/provenance cost high; reuse bounded candidate practices |
| Permission Expiration P1 planned | Limit temporary authority | Clock/revocation races and replay | Per-call check modest; needs authoritative grant/version model |
| Approval Ledger P1 planned | Bind a human decision to exact operation/parameters | Spoofed approver, approval reuse, secret persistence | Durable metadata cost; high identity/UX responsibility |
| Local Security Report P2 planned | Share configuration/security findings safely | Paths/identities/credentials leaking into exports | Bounded export cost; extend redacted inspector with explicit scope, not a certification badge |

## Prioritized implementation sequence

P0 means security/correctness; P1 core UX; P2 developer productivity; P3 ecosystem; P4 research. Dependencies precede attractive interfaces.

| Stage/status | User problem → implementation | Architecture/security/dependencies | Tests/docs/acceptance |
| --- | --- | --- | --- |
| N0 P0 native engineering accepted | Trust Windows audit privacy and exact artifact execution | Finish8C helper/native evidence, report original failures and remaining human gates | All native ACL/storage/extracted cases pass on same source; strict audit; no weakened findings |
| N1 P1 implemented and native-tested | Understand current decisions without execution | Shared pure evaluator, security CLI, tested tutorial/Rust example, baseline; no new runtime authority | Matrix/process/no-write/secret-safe tests and native/MCP regressions; this plan and CLI guide |
| N2 P1 implemented; native accepted atc38cb76 | Diagnose setup problems and bootstrap safely | Structured doctor findings and documented source/offline install; no silent repair or explicit network probes | Real malformed/insecure/full-store regressions and tested walkthrough;104 local Rust/77 tooling tests; Linux/Windows compilation only |
| N3 P0/P1 planned | Safely introduce stronger operations | Versioned identity/resource/grant/budget/approval envelope and explicit state machine before writes/process/network | Abuse-case/expiry/revocation/replay tests; threat/design review and migration notes |
| N4 P2 planned | Productive reproducible contribution | Completion/help/schema docs, source examples, policy diff/richer resource simulation and supported-platform matrix | Compile and execute every claimed example; no fake workflow/plugin tutorial |
| N5 P3 deferred | Optional automation/ecosystem | Typed deterministic workflow core, permission-bound adapters, mock providers; depends N3 | End-to-end cancellation/budgets/approval/rollback limits, no implicit trust between servers |
| N6 P4 research | Stronger isolation/replay/attestation | Native sandbox feasibility, independently anchored audit tamper evidence, reproducible builds/provenance | Independent platform evidence, measured overhead and documented non-goals; separately authorized signing/publication |

## Community, compatibility and migration

Reuse README, security/contribution/conduct/governance/maintainer guides and templates; do not invent additional maintainers or fake administrative controls. Assign and test private security/conduct routes, notifications and review/release responsibilities. GitHub reporting and branch protection require explicit administrative decisions; code upload approval alone does not configure them. Existing MIT licensing stays unchanged; dual licensing and DCO/CLA need ownership/contributor/legal review.

Rust floor1.89 and primary1.100.1 have distinct evidence. Native latest runners are tested images, not every Linux distribution/Windows version/filesystem/architecture. Public Rust APIs remain pre1.0; document intended stability before external extension adoption. Add schema versions before breaking JSON/config changes, preserve old commands where practical, announce deprecations with migration examples and never silently widen grants. Version0.1.0 remains unreleased; do not call it stable because CI passes.

## Release acceptance checklist

- [ ] Exact reviewed source revision has passing Linux/macOS/Windows CI, native Ubuntu/Windows downloaded-binary acceptance and Rust1.89 checks; record runs/images/commands/exits/counts.
- [ ] All current inspector/example/MCP/confinement/redaction/audit/Windows ACL regressions pass; no failure hidden by retry or `continue-on-error`.
- [ ] Format/check/all-target/strict Clippy, unit/integration/doctests, example compilation, optimized builds and tooling pass; zero-case doctests are labeled honestly.
- [ ] Fresh strict advisory audit, locked dependency/notice inventory and final distribution legal review; missing winapi GNU notices remain blockers until resolved.
- [ ] Secret scanning/least-privilege workflow review, exact archive/hash/extraction checks and real source provenance; checksums are not authenticity.
- [ ] Supported client/platform/config/output/API claims and known limitations are documented at their actual scope.
- [ ] Actual private reporting/contacts, branch review policy, release responsibility and publisher identity decisions are verified by humans.
- [ ] Separate explicit authorization exists before any signing, tag, public release artifact, publication or deployment. The current platform-engineering brief permits local work only; earlier source-push authorization is historical.

Checklist items are gates, not assertions that they passed. Actual results, failure resolutions and remaining blockers belong in the validation report/TASKS, with retained raw evidence.


## Accepted increment evidence

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Counts:91 Rust tests on Linux/macOS,87 on Windows;77 tooling tests, five explicit POSIX-only skips on Windows. Native Windows helper13 plus storage3 are included in those totals. The remaining checklist is for future public release readiness, not a claim that this development source is released.


## Current platform-engineering continuation

The next selected P1 increment implements structured offline Doctor locally, with fixed safe findings, preserved legacy success/error fields and real audit failure regressions. The latest brief prohibits pushing/distributing changes, so historical hosted acceptance is not current-source evidence. Policy Explain already exists. Policy simulation/graph/security diff/replay and gateway/budget/provider modules remain staged future work, not placeholder commands. See docs/DOCTOR.md and the current platform-engineering report.

Final local evidence and explicit feature-status labels are in ANVILYN_PLATFORM_ENGINEERING_REPORT.md. Native current-source validation is BLOCKED; maintainer readiness is failed rather than waived. No source commits, uploads or settings changes accompany this continuation.

## P1.2 continuation

The later P1.2 brief adds bounded nonexecuting capability-request simulation locally; earlier Doctor-only deferral statements above retain their historical scope. `policy simulate` reuses the actual evaluator, requires a real policy, rejects executable/approval declarations and does not initialize Runtime/audit. There is no approval-required execution capability to simulate: unsupported actions remain denied, approval model is explicitly not_implemented. Resource/workflow execution simulation, graph/diff/replay/gateway/provider budgets remain deferred. Native current-source Linux/Windows acceptance remains blocked by unavailable authorized routes and no external source uploads. Exact evidence and governance gates are in ANVILYN_P1_2_NATIVE_VALIDATION_POLICY_SIMULATION_REPORT.md.

## P1.3 hosted acceptance

At c38cb76c4b63ac017c1bb345848b1b13fd337b35, actual Linux/Windows/Mac source checks and native Linux/Windows downloaded-binary/ACL/security execution passed. Earlier local-only/blocked statements above describe historical checkpoints and were superseded by explicit owner upload/native-CI approval. No execution/approval/provider scope widened. Exact evidence: ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. Human release and intended-client gates remain open; no signing/publication/tag/deployment/settings change.

## P1.6 guided project understanding

ONBOARDING.md documents actual onboard/readiness and nonexecuting client preview commands plus a real synthetic-project MCP walkthrough. These extend the existing CLI/Doctor/Policy without a new runtime capability or dependency. Current product sequencing is ROADMAP.md; older inventories/measurements above remain dated evidence, not automatic acceptance of later source. Task-focused context, audit resilience, diff review, SDK/dashboard/execution remain proposals.
