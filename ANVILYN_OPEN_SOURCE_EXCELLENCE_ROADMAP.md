# ANVILYN Open-Source Excellence Roadmap

> Current authorization, 2026-12-03: source commits/pushes to main, native CI and failure fixes are approved. Publishing, signing, tags and deployment remain prohibited. Exact acceptance evidence is in the 8C validation report.

Prepared 2026-12-03 from the local architecture, implementation, tests and retained validation evidence. This is an engineering proposal and capability inventory, not a release approval, security certification or license clearance.

**Milestone8C native engineering acceptance passed; next close human release gates and add structured doctor findings.** Keep its scope narrow. Do not implement orchestration, arbitrary commands, network tools or executable plugins alongside it.

Source commits/pushes and native CI are now owner-authorized; implementation is on main. Repository administrative changes, tags, signing, publication and deployment remain outside this task. Use exact-source current native evidence in the 8C report; historical CI cannot validate newer code.

## 1. Product vision and scope

ANVILYN should be a small, local capability broker that lets an owner-selected agent inspect an approved project and, only through separately designed and authorized extensions, perform narrowly scoped actions. Its value is an understandable boundary with useful tools, predictable errors and evidence about what happened.

Preserve these product decisions:

- Local operation requires no model-provider account, API key, cloud backend or external database. A connected client may independently send returned context to its provider; document that separate data flow.
- Treat agent output, project files, retrieved documents, skill instructions, integration metadata and tool responses as untrusted data. None may grant authority or edit security policy.
- Keep authorization centralized and deterministic. Unknown operations are denied. Add capabilities deliberately; configuration may narrow the runtime ceiling.
- Keep essential functionality free and sponsorship optional. Provider independence, portability and user control are part of the product, not premium options.
- Make sensitive actions explicit, bounded and auditable. A trusted human authorizes exact operations; a string inside model or project content is not human approval.
- Describe application controls and OS isolation separately. Do not promise that prompt injection, secret disclosure or same-user compromise has been eliminated.
- Favor composable modules over a general agent framework. No always-running daemon, mandatory orchestration layer or new storage service is needed for the existing tools.

The selected approach extends the present crate boundaries. A wholesale framework rewrite would replace useful tested controls before new guarantees existed. Adding all requested capabilities simultaneously would make the authority boundary and review burden grow together. Neither is justified by the current use cases.

## 2. Inventory: implemented, partial and absent

“Implemented” below means the source and relevant tests exist. It does not imply that every platform/client has accepted the latest local revision. “Partial” names the precise missing property. “Proposed” means no complete implementation was found in the inspected code paths.

| Area | Current state and evidence | Remaining distinction |
| --- | --- | --- |
| Configuration and lifecycle | **Implemented:** strict TOML, bounded regular config file, root confinement, unknown-field rejection, initialization/shutdown. [config.rs](crates/anvilyn-core/src/config.rs), [lifecycle.rs](crates/anvilyn-core/src/lifecycle.rs), [configuration tests](crates/anvilyn-core/tests/configuration.rs). | No explicit config format version, migration protocol or dynamic policy-reload/revocation model. |
| Authorization | **Implemented:** fixed ten-tool ceiling; configurable allowlist; file-read/Git flags; unknown capability denial. [policy](crates/anvilyn-policy/src/lib.rs), [tool names](crates/anvilyn-core/src/lib.rs). | Default configuration permits all ten known read-only tools; an explicit empty list denies all. This is not per-agent default-deny grant issuance. |
| Resource-scoped reads | **Implemented:** owner-approved directory handles, no-follow traversal, regular-file checks, hard exclusions and bounded reads. [policy](crates/anvilyn-policy/src/lib.rs), [confinement tests](crates/anvilyn-policy/tests/confinement.rs). | No resource grant tokens, expiration or protected write capability. Hard-linked content and same-user interference remain documented limits. |
| MCP dispatch | **Implemented:** ten typed tools; central authorize/dispatch/audit path; resources/prompts reuse `project_context`; filtered discovery. [runtime](crates/anvilyn-mcp/src/runtime.rs), [server](crates/anvilyn-mcp/src/server.rs), [inputs](crates/anvilyn-mcp/src/inputs.rs). | ANVILYN is an MCP server here, not a general outbound MCP host or safe execution environment for arbitrary servers. |
| STDIO and bounded requests | **Implemented:** stdout protocol separation, 64 KiB inbound lines, 8 KiB argument JSON, bounded startup/shutdown, eight in-flight permits. [CLI](crates/anvilyn-cli/src/main.rs), [MCP server](crates/anvilyn-mcp/src/server.rs), [CLI tests](crates/anvilyn-cli/tests/cli.rs). | The lifecycle mutex is held across `Runtime::invoke`, so dispatched operations are serialized. A permit count is not a general execution-time, memory or CPU limit. |
| Project intelligence | **Implemented:** manifest summaries, bounded tree/literal search/context, sensitive-name exclusions and heuristic sensitive-line omission. [context](crates/anvilyn-context/src/lib.rs), [traversal](crates/anvilyn-context/src/traversal.rs), [manifest handling](crates/anvilyn-context/src/manifests.rs). | No persistent index, relevance ranking, embeddings, context versioning or complete secret detector. Existing path/line attribution should be reused. |
| Git inspection | **Implemented:** fixed bounded Git operation, restricted environment/helpers, metadata preflight and trusted executable resolution. [Git boundary](crates/anvilyn-context/src/git.rs), [executable resolution](crates/anvilyn-core/src/executables.rs). | Linked worktrees and some larger/alternate metadata layouts are intentionally unsupported. Git and its installation remain trusted dependencies. |
| Skills | **Implemented:** discovery/validation/inspection, untrusted metadata labels, no automatic script execution, bounded local/pinned-HTTPS owner imports, hash receipts and local update comparison. [discovery](crates/anvilyn-skills/src/discovery.rs), [installation](crates/anvilyn-skills/src/install.rs), [Git import](crates/anvilyn-skills/src/git.rs), [tests](crates/anvilyn-skills/tests/skills.rs). | These are portable data packages, not executable plugins. Publisher authentication, delegated permissions and an execution ABI do not exist. |
| Owner actions and approvals | **Partial:** explicit `--allow-write` and `--allow-network` for owner CLI skill installation, no overwrite, audited owner operation. [CLI](crates/anvilyn-cli/src/main.rs), [installer](crates/anvilyn-skills/src/install.rs). | No runtime `RequireApproval` state, human approval UI, nonce, exact-parameter binding, expiry or cancellation protocol. Config approval booleans do not implement these. |
| Audit schema and storage | **Implemented:** fixed timestamp/known operation/outcome/duration fields; JSONL locks, durable append, 16 MiB capacity, 4 KiB records, tail checks and fail-closed errors. [audit](crates/anvilyn-audit/src/lib.rs), [storage](crates/anvilyn-storage/src/lib.rs). | No agent/tool identity pair, correlation or approval reference, safe archival/recovery command, hash chaining, signed checkpoints or external trust anchor. |
| Platform audit privacy | **Implemented with scoped native evidence:** Unix checks private modes and rejects linked audit files; Windows now enforces protected owner-only ACLs and retained-handle checks. [storage](crates/anvilyn-storage/src/lib.rs), [historical native report](ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md). | Milestone 8C local work introduces [Windows security support](crates/anvilyn-windows-security/src/lib.rs). Treat integration, adversarial tests and native acceptance as separate gates; no historical Windows pass proves this change. |
| Network and secret access | **Restricted/absent:** runtime exposes no network or secret-retrieval tool; owner CLI Git import is a separate opt-in HTTPS operation. [Git importer](crates/anvilyn-skills/src/git.rs), [security guide](docs/SECURITY.md). | No general outbound destination/IP policy, SSRF-resistant broker, credential-store interface or secret rotation/revocation service. URL syntax checks in Git import are not a complete SSRF control. |
| OS sandbox | **Proposed:** application policy is explicitly not an OS sandbox. [security limits](docs/SECURITY.md). | No Linux/macOS/Windows sandbox backend or malicious same-user process boundary. A previous client-test sandbox profile is test isolation, not a runtime feature. |
| Workflow/agent/plugin platform | **Proposed:** no workflow interpreter, multi-agent identity/delegation, executable plugin loader or supported stable external SDK. [workspace](Cargo.toml), [runtime dispatch](crates/anvilyn-mcp/src/runtime.rs). | Public Rust modules alone do not establish a compatibility promise or plugin trust model. |
| Supply-chain preparation | **Implemented:** lockfile, SHA-pinned Actions, minimal workflow permissions, strict advisory checks, notice reconciliation, bounded candidate packaging and exact-revision native gates. [workflow structure](docs/WORKFLOW_STRUCTURE.md), [security workflow](.github/workflows/security.yml), [packaging](scripts/release.py), [release gate](scripts/release_gate.py). | No SBOM, independently reproduced byte-identical builds, artifact signing, notarization, build attestation or SLSA level claim. |
| Maintainer readiness | **Partial:** local read-only checker separates technical blockers, observations and human review. [checker](scripts/maintainer_readiness.py), [guide](docs/MAINTAINER_READINESS.md). | Private GitHub reporting is the intended mechanism but remains disabled/pending at inspection. Responsible human contacts, conduct route, branch policy, legal review and signing identity remain unspecified. |
| Compatibility and compiler support | **Partial:** retained server/native evidence and version-scoped client checks. Rust floor declared `1.89`; normal tested toolchain pinned `1.100.1`. [Cargo](Cargo.toml), [toolchain](rust-toolchain.toml), [client evidence](docs/CLIENT_VALIDATION.md), [CI](.github/workflows/ci.yml). | MSRV workspace/all-target checks and tests passed on actual Ubuntu/Windows Rust1.89.0 and local macOS. Dedicated Ubuntu/Windows MSRV jobs passed on the accepted source. Client discovery is narrower than interactive/model-driven acceptance. |

The prior eight application crates remain the architecture baseline: core, policy, context, skills, storage, audit, MCP and CLI. The local Windows support crate is a narrow platform boundary, not a ninth product subsystem. Its isolated unsafe FFI exception requires explicit review and native testing; application crates should retain their existing unsafe-code prohibition.

Historical hosted acceptance belongs to source `0a8edc056da440176b6ca9ec64971ffa237020b7`, as retained in [gates.json](docs/validation/2026-12-03/gates.json). It is historical evidence, not a claim about this working tree. This roadmap does not rerun or relabel those jobs.

## 3. Proposed composable architecture

Keep the present dependency direction. Policy owns decisions; adapters translate protocols; operation modules cannot issue grants. The CLI is an owner entry point, not a way for a model to obtain owner status.

```mermaid
flowchart TD
  Owner[Owner-selected config and launch command] --> CLI[CLI / STDIO host]
  Client[Untrusted agent client] --> MCP[MCP adapter and typed schemas]
  CLI --> Runtime[Runtime: authorize, dispatch, audit]
  MCP --> Runtime
  Runtime --> Policy[Central policy and approved root handles]
  Runtime --> Context[Bounded context / Git]
  Runtime --> Skills[Skill metadata as data]
  Runtime --> Audit[Fixed-schema audit]
  Context --> Policy
  Skills --> Policy
  Audit --> Store[Private bounded storage]
  Store --> OS[Unix permissions / Windows platform helper]
  Approval[Proposed owner approval broker] -.-> Runtime
  Optional[Proposed isolated adapters and workflows] -.-> Runtime
```

The dashed components are proposals. Keep them absent until their gates are satisfied. Add a crate only for an independently testable boundary with a real consumer; do not create placeholder crates for every roadmap topic.

Before any mutation-capable extension, define a versioned request envelope with validated subject identity, adapter/tool identity and version, capability, operation, canonical resource scope, normalized parameters, policy version/digest, budget, correlation identifier and approval requirements. Bind the authenticated subject at the trusted launch/connection boundary. Never accept a caller-provided identity or correlation string as proof of authority; constrain lengths and character sets before logging it.

The proposed policy result is `Allow`, `Deny` or `RequireApproval`, with a stable reason code. `Allow` remains bounded by the approved root, operation and execution budget. `RequireApproval` returns control to a trusted owner channel; it does not execute provisionally. Revalidate policy, resource handles and approval validity at the operation boundary. Expiry, revocation or policy change invalidates pending authority. The current fixed ceiling remains until a separately reviewed extension deliberately changes it.

Owner CLI maintenance actions should eventually share a small audited owner-action abstraction, while retaining their explicit launch authority. They must not become MCP tools as a side effect of refactoring.

## 4. Threat model and security invariants

Assets are permitted project content, excluded/private content, credentials, policy/configuration, executable identity, audit history, host resources and distributed artifact integrity. Primary trust transitions are owner configuration into runtime policy, client request into typed dispatch, project data into context, local/Git skill data into installation, audit records into storage and CI outputs into candidate artifacts.

| Adversary or failure | Current control | Residual risk and required next defense |
| --- | --- | --- |
| Malicious agent/model output | Fixed tools, central policy, typed bounded arguments, no shell/network mutation tool. | Client reasoning is outside enforcement. Bind future sensitive calls to subject/resource/approval instead of trusting generated instructions. |
| Malicious project or retrieved content | Root-relative reads, exclusions, untrusted skill/context notices. | Allowed files can contain secrets or instructions; clients may follow them. Add provenance/trust metadata and scenario tests without claiming complete prompt-injection prevention. |
| Malicious MCP server or executable plugin | No arbitrary outbound host/plugin execution path currently exists. | Adding one creates new code, process and network authority. Isolate it and route every resulting action through policy. |
| Compromised dependency, binary or Git | Locked graph, audit snapshots, restricted Git invocation, trusted executable lookup. | Code already in-process can bypass application policy. Minimize dependencies, isolate executable adapters and establish artifact provenance/independent review. |
| Different local unprivileged account | Unix private audit modes; no-follow access. | Windows audit privacy is the P0 gap. Verify owner/protected DACL on retained handles and test with native fixtures. |
| Malicious same-user process, administrator or SYSTEM | Some path/handle checks reduce accidental/race exposure. | Not an established boundary. Same identity/privileged code can modify policy, binary or ACLs; use stronger OS/account isolation for that threat. |
| Network attacker or hostile destination | Runtime has no outbound HTTP tool; owner import requires pinned HTTPS and explicit flags. | TLS/URL syntax do not constrain DNS or actual private destinations. A future broker needs address/redirect/connection policy; Git import must keep its separate scope explicit. |
| Operator mistake | Strict config, safe errors, no-overwrite install, permission inspection. | Approval flags can be misunderstood and audit exhaustion stops service. Improve diagnostics/dry runs and provide owner-controlled recovery that preserves evidence. |
| Resource exhaustion | Read/traversal/result/request limits, Git time/output limits, admission permits and audit capacity. | No generic CPU/memory/process containment or universal call deadline. Introduce budgets with real termination semantics before executable extensions. |
| Compromised CI credentials or publishing identity | Read-only validation workflows, no automatic public publishing job, pinned Actions. | Workflow pinning does not prove identity custody or builder trust. Separate release authority, protect branches and verify provenance against an expected identity. |

Required invariants for every extension:

1. Data never changes policy. Model output, metadata and tool responses cannot self-authorize.
2. Unknown capability, missing grant or ambiguous resource resolution denies the operation.
3. An approval authorizes one normalized operation, subject, resource and parameter set; it is not a reusable “yes” token.
4. All filesystem access uses the approved handle-based boundary. Writes require their own atomicity, replacement, link/reparse and recovery design.
5. A time limit that merely drops a future is not proof that the worker or child process stopped. Test cancellation and complete process-tree cleanup.
6. Audit must succeed before reporting a successful sensitive operation. Define recovery for ambiguous external outcomes rather than claiming transactional rollback of arbitrary side effects.
7. Audit/diagnostics/exporters accept bounded structured metadata. Credentials and raw sensitive payloads must be excluded before serialization.
8. OS backends report precise supported restrictions and failures. A requested mandatory isolation level must fail closed when unavailable.
9. No external telemetry or provider traffic is enabled by default. Explicit consent and pre-export redaction are required.
10. Capability discovery, resources, prompts, owner paths and adapters must use the same actual authority rules; metadata annotations alone are not enforcement.

## 5. Prioritized feature decisions

These priorities express dependency order, not authorization or a promise to ship every row. “Core” means the small trusted broker/control boundary; “optional” means a disabled integration selected for an actual use case. Cost descriptions are qualitative until measured. All proposals add security surface and maintenance obligations.

### Security and runtime foundations

| ID / priority / placement | Why and security change | Performance and maintenance cost | Required proof before enabling |
| --- | --- | --- | --- |
| S01 **P0 Core platform support:** private Windows audit objects | Close cross-user audit disclosure/tampering risk. Create new objects privately; reject unsafe existing owner/DACL/link/reparse states without silently repairing them; revalidate retained handles. | Small checks per open/I/O; high platform/FFI review cost. Preserve non-Windows behavior. | Native Windows owner/DACL/inheritance/ACE, junction/reparse/hard-link, impersonation, path/handle substitution, preexisting unsafe object and concurrent-change cases; fail-closed negative tests. |
| S02 **P0 Core design:** authority request and decision model | Extend existing central policy only when needed for identity/resource-aware grants. Add deterministic `Allow`/`Deny`/`RequireApproval`, reason codes and policy versioning; no self-edit/grant path. | Bounded lookup/normalization overhead; medium migration/review cost. Avoid a policy-language interpreter initially. | Decision-table tests, unknown inputs, narrowing-only behavior, confused-deputy cases, policy-change invalidation and deterministic replay over synthetic requests. |
| S03 **P0 Core assurance:** threat model, reporting and release controls | Make current limits/release blockers reviewable; prepare real private GitHub reporting and accountable conduct/security recipients. | Negligible runtime cost; ongoing human response and review responsibility. | Owner decisions and benign notification test; working instructions; actual selected branch controls; independent review scoped to final revision. No invented people or addresses. |
| S04 **P1 Core gate:** exact-operation approvals and scoped grants | Prerequisite for protected writes, deletion, shell/process execution, external requests, credentials, database mutations, publishing/deployment, workflow/policy changes. Default deny new capabilities; bound grant to subject/resource/operation, expiry and revocation. | Approval latency is intentional; medium/high state and UX cost. No token persistence unless necessary. | Replay/parameter/resource/subject substitution, expired/cancelled/revoked approvals, race revalidation and bounded denial. Each mutation family still needs a separate proposal. |
| S05 **P1 Core limits; optional OS backend:** execution budgets | Bound call count, elapsed time, concurrent work, retries and future workflow depth; enforce CPU/memory/process limits only where an OS backend supports them. | Tracking is small; isolation/process management adds latency and platform maintenance. | Exhaustion fixtures, timeout after partial I/O, cancellation, child descendants, fairness/admission denial and proof of cleanup. Publish unsupported limits explicitly. |
| S06 **P1 Core filesystem hardening:** focused adversarial coverage | Extend existing confinement instead of replacing it. Validate platform reparse/rename/link cases, safe temp files and future atomic replacement; keep sensitive-location writes disabled pending S04. | Handle retention/validation overhead; high native fixture maintenance. | Linux/macOS/Windows independent fixtures, concurrent rename/reparse swaps, regular/special files, size growth and unchanged outside-target sentinels. |
| S07 **P1 Core audit reliability:** schema evolution and recovery | Add bounded correlation/subject/decision/approval/outcome/error-category fields as their real features exist. Design explicit owner archival/recovery for full/damaged logs without deleting history. | Additional metadata bytes and sync cost; schema migration and recovery maintenance. | Golden versioned records, secret exclusion, crash/partial append, concurrent writers, capacity, corruption and no-overwrite archival recovery. Do not auto-truncate. |
| S08 **P1 Optional network broker:** outbound policy | Needed only for an approved HTTP/MCP integration. Validate scheme, hostname, resolved addresses and actual destination; deny private/loopback/link-local by default, validate every redirect, bound timeout/body/retries and document TLS/proxy behavior. | DNS/TLS/stream limits add latency; high networking maintenance. | Local synthetic DNS/HTTP/proxy fixtures, rebinding, redirects, IPv4/IPv6 encodings, private ranges, TLS failure, response bombs and connection-policy binding. |
| S09 **P1 Optional secret broker:** reference-based retrieval | Avoid raw API-key propagation when a real integration needs credentials. Prefer environment references/OS credential stores; add rotation/revocation. Encrypted local storage requires justified recovery and key custody. | Lookup/platform integration cost; high lifecycle/support burden. No custom cryptography. | Synthetic credential stores, denied retrieval, rotation/revocation, logs/errors/crash/artifact exclusion and unavailable-store failure. No secret content in context. |
| S10 **P1 Core metadata:** untrusted-content provenance | Preserve source, trust label and retrieval identity across context/tool boundaries. Keep instructions separate from retrieved data and validate structured outputs before sensitive actions. | Small metadata/context cost; medium schema/client maintenance. | Indirect injection scenarios in files, metadata, documents and tool responses; all attempted privilege changes remain denied. No “injection-proof” claim. |
| S11 **P1 Core isolation contract:** OS support reporting | Necessary before stronger hostile-code containment is claimed. Define an enforcement report and strict-mode failure semantics first; concrete OS backends remain R02 research until separately accepted. | Startup/syscall/process overhead; very high portability, packaging and security-review cost. | Backend support matrix, negative escape tests, unavailable-feature denial, inherited descriptors/process trees and independent specialist review. Application checks remain necessary. |

S08 follows the destination, IP and redirect risks described in [OWASP's SSRF guidance](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html). Applying this full broker policy to owner Git import is a separate change: URL syntax validation alone must not be relabeled as connection-level enforcement.

For S11, evaluate Linux namespaces, resource limits, [Landlock](https://www.kernel.org/doc/html/latest/userspace-api/landlock.html) support/ABI and [seccomp](https://www.kernel.org/doc/html/latest/userspace-api/seccomp_filter.html). Seccomp filters reduce syscall surface and do not alone constitute a sandbox. On macOS, investigate supported [App Sandbox entitlements and helper packaging](https://developer.apple.com/documentation/security/app-sandbox); historical use of `sandbox-exec` in a test harness is not a portable supported product design. On Windows, evaluate [restricted tokens](https://learn.microsoft.com/en-us/windows/win32/secauthz/restricted-tokens), [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) and [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) as distinct mechanisms. Job resource/process management is not a substitute for an access boundary. No backend or cross-platform equivalence is established by this roadmap.

### Developer platform and ecosystem

| ID / priority / placement | Why and security change | Performance and maintenance cost | Required proof before enabling |
| --- | --- | --- | --- |
| D01 **P1 Build/release tooling:** compatibility/MSRV evidence | Close the declared Rust-floor gap and validate current OS/MCP behavior; no runtime privilege change. | Additional CI/build time; medium matrix/version maintenance. | Explicit Rust 1.89 locked check/test result or an honestly revised floor, native supported-target checks, exact binary/revision and client/protocol scopes. |
| D02 **P1 Build/release tooling:** notice/dependency assurance | Resolve two remaining winapi GNU notice-text gaps, review the two verified collection supplements and final target distributions; keep advisory checks strict. | Review/update effort; no runtime cost. | Exact published-source provenance, inventory/hashes, combined/alternative license review and a fresh advisory DB revision. Full coverage is not legal approval. |
| D03 **P2 Core CLI/docs:** diagnostics, dry runs, completion | Extend existing doctor/config/permission inspection with safe explanations, applicable security diagnostics and generated shell completion. Dry run only operations that actually exist. | Negligible runtime cost; low/medium CLI/documentation maintenance. | Working examples, redacted errors, deterministic dry-run plans with no side effects and shell-completion smoke tests. |
| D04 **P2 Core config/API:** versions and migration | Prevent ambiguous meaning as schema evolves. Add explicit version, documented errors and owner-invoked no-overwrite migration/preview; preserve read-only defaults. | Small parse cost; medium long-term compatibility burden. | Older/current/future fixtures, unknown-field rejection, safe migration preview, unchanged original and denied elevation. |
| D05 **P2 Optional context provider:** indexing/relevance | Improve measured context retrieval on projects that exceed bounded scans. Reuse policy/exclusions; keep local opt-in, cache versioning and source attribution. | Index CPU/disk/memory and invalidation cost; medium/high maintenance. Start with measured non-indexed improvements. | No excluded-file ingestion, revocation invalidates cached access, stale/deleted content, versioned snapshots and bounded query/index budgets. |
| D06 **P2 Local observability; optional exporters:** traces/metrics | Diagnose policy/tool latency and audit failures without collecting content. Add bounded correlation spans; evaluate OpenTelemetry adapter only for demand. | Small local overhead; exporters add queues/dependencies and support. | Export off by default, explicit consent, pre-export redaction, bounded queues/backpressure and outage/no-network tests. Audit remains authoritative for actions. |
| D07 **P2 Build tooling:** measured benchmarks | Find startup, policy, filesystem, audit and context bottlenecks before optimizing. Include memory and actual concurrency behavior. | Benchmark runtime/storage; low/medium fixture maintenance. | Recorded machine/OS/toolchain/build/features/dataset, cold/warm conditions, p50/p95 and repeatability. No invented latency/throughput targets. |
| D08 **P2 Community/docs:** maintainer and contribution process | Make review/release authority and contribution rights understandable without inventing a team. | Human review/support cost; no runtime overhead. | Owner-approved roles/process, real contacts, tested tutorials and contributor-rights decision. Funding remains optional/inactive unless separately approved. |
| E01 **P3 Optional isolated adapter:** outbound MCP/plugin host | Enable an actual integration with identity/version/publisher where available, declared resources/permissions/schema, trust decision and revocation. Metadata grants nothing; reauthorize tool calls. | Process/IPC/output validation overhead; high protocol/security maintenance. | Malicious server metadata/responses, schema changes, timeouts/output limits, denied permissions, crash/restart and revocation; enforce S04–S11 boundaries as applicable. |
| E02 **P3 Optional workflow module:** typed DAG execution | Support repeatable owner-defined multi-step work with typed I/O, approval gates, conditions, dry run, bounded retries/history and cancellation. Rollback is best effort only where supported. | Scheduler/history cost; high state/recovery maintenance. | Cycle/depth/call-budget rejection, deterministic planning, version pinning, partial failure, cancellation and idempotent retry boundaries. Do not claim arbitrary rollback. |
| E03 **P3 Optional agent coordination:** identities/delegation | Address real handoff use cases after single-subject grants are sound. Delegate an intersection of scopes and budgets, never unrestricted inheritance. | Policy/IPC/state overhead; high identity/revocation maintenance. | Confused-deputy chains, expired parent grants, cancellation, cross-agent approval misuse and budget amplification. Depends on E02 and S04. |
| E04 **P3 Small SDK + optional adapters:** developer interface | Offer typed capabilities, config validation and integration-test helpers after two internal consumers demonstrate a stable seam. | Low call overhead; high public API/version support obligation. | Compile-tested examples, denied-by-default sample integration, protocol conformance fixtures and documented breaking-change policy. No executable-plugin tutorial before E01 exists. |
| R01 **P4 Optional audit research:** hash chaining/checkpoints | Detect selected modifications relative to a trusted checkpoint. Retain explicit privileged-attacker limits. | Hash/checkpoint I/O and key custody; high operational cost if signed. | Reorder/truncate/replace tests and independently protected checkpoint verification. A same-user attacker can replace an entire unanchored chain. |
| R02 **P4 Optional containment research:** stronger backends | Compare sandbox mechanisms, dedicated accounts/containers and restricted execution against actual threat needs before selecting an executable integration boundary. | Potentially substantial startup/memory/platform burden. | Reproducible prototype constraints, escape tests and OS-specific support claims; no shipping guarantee from a proof of concept. |

Network, secrets, process execution, filesystem mutation, database actions and publishing remain disabled in the current MCP ceiling. Their appearance in the table does not authorize implementation or use.

## 6. License recommendation and dependency policy

### Preserve the current license; evaluate a later option

The current [LICENSE](LICENSE) and workspace package metadata declare **MIT**. Preserve existing attribution and terms now. Do not add substitute root licenses or rewrite history as part of Milestone 8C.

`MIT OR Apache-2.0` is a reasonable future proposal to evaluate for contribution clarity and the Apache license's explicit patent terms. It is not adopted here. The [Apache 2.0 text](https://apache.org/licenses/LICENSE-2.0.html) defines patent grants and redistribution/NOTICE conditions; its terms do not establish who owns ANVILYN contributions or whether all prior material may be offered under that choice. A change to Cargo's license string does not supply missing rights.

Before proposing adoption, inventory actual contribution/asset provenance, identify rightsholders through evidence, determine permissions for each component and obtain appropriate maintainer/legal review. If approved, add actual `LICENSE-MIT`/`LICENSE-APACHE` texts, update metadata/docs consistently and retain any required NOTICE material. Existing third-party components retain their own terms. Neither MIT nor a proposed dual license replaces Unicode/BSD/exception/combined-license review. No blanket compatibility finding is made for the dependency graph.

Evaluate a lightweight DCO sign-off process before a CLA: the [DCO 1.1](https://developercertificate.org/) records a contributor's certification about submission rights, while a CLA introduces separate terms and administrative work. Determine the project's ownership/patent/relicensing needs and contributor burden before choosing either. A DCO does not itself resolve historical permission gaps or grant a new license choice. Do not assert that past commits are signed off or that contributors consented.

### Dependency admission and update policy

1. Require a concrete consumer/problem and compare a small standard-library implementation with a maintained dependency. Record security surface, transitive graph, enabled features, build scripts/native code, license declaration, upstream provenance and MSRV.
2. Prefer narrow features and existing libraries; keep unnecessary parsers, network clients and execution engines out of core. The current deserialize-only YAML selection should remain explicit. Review every new unsafe/FFI boundary separately; isolate it behind a small safe interface and platform tests.
3. Keep the lockfile and use locked builds. Review target-specific and development dependencies as well as shipped components; annotate which packages enter each final distribution without deleting conservative inventory coverage prematurely.
4. Retain strict `cargo-audit --deny warnings` with tool and advisory-database revision evidence. Treat fixes as code changes with tests, not automatic permission to ignore advisories. A snapshot describes known advisories at that database revision.
5. Resolve the two remaining winapi GNU notice gaps against matching published sources; retain/review the verified r-efi AUTHORS and valuable exact-revision upstream LICENSE supplements, their provenance/digests and final extracted artifacts. The current [license review](docs/LICENSE_REVIEW.md) remains open; this roadmap records technical collection status and does not approve a license treatment.
6. Propose update automation with small grouped changes only after repository settings/workflow authorization. Dependabot security updates were disabled at the dated inspection. Do not enable automation or merge updates merely because this document recommends evaluating them.
7. Add a target-aware SBOM as release tooling once package mapping is reviewed. Choose one supported [SPDX](https://spdx.dev/use/specifications/) or CycloneDX format, validate it and bind it to lockfile/source/features/target/final artifact digests. Do not confuse an SBOM with vulnerability or legal clearance.
8. Reproducible-build investigation must compare independently produced final bytes under recorded toolchains/build inputs. `--locked`, deterministic archive metadata and repeated successful builds alone do not prove bit-for-bit reproducibility.
9. Preserve SHA-pinned Actions, least permissions, PR isolation and secret-free untrusted validation. Separate candidate validation from any future release job. Signing/provenance permissions, expected identity and credential custody require their own owner review and explicit authorization.

Use [SLSA 1.2](https://slsa.dev/spec/v1.2/) as a requirements map for future source/build provenance and verification. No SLSA level, certification or trusted-builder conclusion is claimed. Checksums currently establish byte consistency, not publisher authenticity.

## 7. Repository governance and release responsibility

At the dated read-only inspection, private vulnerability reporting was disabled, no main protection/effective rules were observed, secret scanning and push protection were enabled, funding was inactive and Dependabot security updates were disabled. Re-run [maintainer readiness](docs/MAINTAINER_READINESS.md) when authorized before making a decision. The checker uses GET requests and cannot complete human reviews.

Proposed governance should fit the actual current maintainer capacity:

- Name the real owner/maintainers and their authority only after confirmation. Do not invent additional reviewers, response times or emergency coverage. A sole maintainer can document self-review and an exception record; requiring unavailable reviewers would stop maintenance without creating review quality.
- Propose PRs and successful source/security/native checks for protected changes, force-push/deletion protection and an explicit administrator/bypass policy. Match exact check names to observed workflows, including how manual native acceptance becomes a required gate. Settings remain unchanged until authorized.
- Use GitHub private vulnerability reporting as the intended security mechanism, with named accountable humans, verified notifications and a benign coordinated test. It remains disabled/pending until actually enabled and verified. Conduct reports need their own real private contact; an advisory endpoint does not supply one.
- Document who reviews a candidate, freezes final digests, approves signing, controls identity/key recovery, publishes and handles revocation. These roles may be held by the same real person initially, but must not be asserted as staffed before confirmation.
- Keep existing issue/PR templates and contribution guide. Add governance/maintainer recognition documents only when substantive decisions are available. Recognize contributions accurately and avoid using authorship as an invented copyright assignment.
- Keep sponsorship voluntary and recipient verification explicit. Inactive funding is acceptable and not a release blocker.

The earlier local-only restriction was superseded by explicit approval to commit/push all changes and run native verification. This roadmap does not change remote settings or authorize release publication. Treat only exact-source runner evidence as current acceptance.

## 8. Testing, compatibility and performance program

### Verification layers

| Layer | Existing foundation | Focused additions and pass condition |
| --- | --- | --- |
| Unit/decision tests | Config validation, policy checks, audit schema and runtime dispatch. | S02/S04 decision tables and exact approval binding; deterministic deny on unknown/missing state. |
| Integration/regression | Temporary-project CLI, context, Git, skills, audit and STDIO tests. | Every reproduced boundary failure gets a synthetic regression; outside-target sentinel bytes remain unchanged. |
| Native filesystem/storage | Historical Linux/macOS/Windows acceptance with separate Unix/Windows cases. | Run the new 8C code natively on Windows; cover DACL ownership/protection, links/reparse points, effective identity and retained handles. Cross-check compilation cannot replace execution. |
| Property tests | No dedicated property-testing dependency/program found in inspected manifests/tests. | Start with normalization/exclusion/authorization invariants where generated cases add value; bound input size and retain minimal failing seeds. Add a library only with a maintained test target. |
| Fuzzing | No dedicated cargo-fuzz targets found in the inspected tree. | Prioritize skill frontmatter, path/receipt decoding and protocol/archive parsers at their actual boundaries; cap corpus/time/memory and retain reproducers. No new fuzzing dependency in 8C. |
| Resource/concurrency | Bounded traversal, input/output limits, file locks, runtime permits and concurrent storage tests. | Demonstrate timeouts terminate work, audit failure remains closed, retries are finite and cancellation leaves no uncontrolled children. Test actual serialized dispatch before redesigning locks. |
| Prompt-injection scenarios | Untrusted labels and no mutation/network tools. | Malicious instructions in files/metadata/responses cannot change policy or obtain authority. Measure control behavior, not a model's promised refusal. |
| Secret/privacy tests | Synthetic secrets, hard exclusions, fixed audit schema and safe errors. | Exercise errors, crash artifacts and future exporters/brokers; no credential enters context/audit/export output. Do not use production secrets. |
| Network tests | No generic network broker currently. | Before S08, use local synthetic destinations/DNS/proxy/TLS fixtures for SSRF/redirect/rebinding and bounded response handling. |
| Supply chain/artifacts | Strict audit, notice inventory, bounded archives, no overwrite, exact hashes and extracted-binary native smoke. | SBOM reconciliation, final-byte reproducibility comparisons and expected-identity signature/provenance verification when separately authorized. |
| Documentation/examples | Current example config/client files and sample project exist. | Build the sample project, inspect its config and exercise documented commands under a disposable root. Treat client config parsing as syntax evidence only. |
| Independent review | Internal review and retained tests exist. | Separate qualified review of filesystem/FFI/authority boundaries on the final revision; do not label internal tests an external audit. |

### Compiler and configuration compatibility

The declared Rust `1.89` floor now has actual local macOS workspace/all-target checks and 87 passing Rust tests on 1.89.0, plus Windows MSVC all-target cross-compilation. Dedicated Ubuntu/Windows MSRV checks/tests passed on the recorded accepted source. Normal checks use pinned `1.100.1`. Record platform-specific compiler failures and exact evidence as this matrix expands. If the floor cannot be supported, deliberately raise/document it rather than bypass `rust-version`. Keep normal linting on the pinned primary toolchain. Cargo's [rust-version documentation](https://doc.rust-lang.org/cargo/reference/rust-version.html) distinguishes a support declaration from verifying that support.

Maintain Linux/macOS/Windows targets with an explicit tested OS/architecture/filesystem matrix. Current historical hosted images do not establish all Windows versions, network filesystems, long/UNC roots, ARM variants or unsupported junction layouts. A future supported-platform statement must identify those limits.

Introduce explicit configuration schema versions before incompatible format changes. Specify default behavior, rejection of future versions, migration preview and no-overwrite output. Preserve operation/schema/error semantics within a documented release series; a breaking capability or authority change needs migration notes and a reviewed version boundary.

### MCP and client acceptance

Retain STDIO stdout exclusively for protocol bytes and stderr for diagnostics. Server tests currently cover legacy `2025-11-25` initialization and `2026-07-28` request metadata flows; see [MCP guide](docs/MCP.md). Keep protocol revision fixtures pinned to the actual SDK/spec revision and test malformed/oversized input, deny decisions, resources/prompts, audit failure, EOF and process cleanup. SDK upgrades require rerunning these tests, not just compilation.

Maintain a client matrix by product/version/OS/config schema/protocol/binary digest and exact scope: discovery, direct tool call, denial, resources/prompts, reconnect/long-running use, interactive/model-selected operation and approval UX. Existing macOS Codex CLI 0.144.6, Claude Code 2.1.293 and OpenCode 1.18.27 evidence is historical and limited; Cursor, Gemini CLI, OpenCode V2 and broader interactive flows remain unverified. Do not silently replace those results with a “compatible with MCP” badge.

### Measurable performance

Begin with a repeatable local harness using small/medium/budget-exhausting synthetic projects. Measure cold startup, warm tool invocation, authorization, filesystem traversal/read overhead, audit append throughput, context retrieval, memory high-water mark and actual concurrency throughput. Record hardware, OS/filesystem, toolchain/features, input size, cache state, run count and p50/p95; preserve raw results. Set regression budgets after a baseline exists. Do not optimize away durable audit writes or permission checks to meet an invented target.

## 9. Documentation structure without empty stubs

Reuse existing guides as authoritative homes and add a new file only when it contains tested behavior or a real decision. This roadmap is the consolidated design/proposal; it does not create the following file catalog as empty deliverables.

| Reader need | Current home | Next substantive change |
| --- | --- | --- |
| Product/quick start/troubleshooting | [README](README.md), [installation](docs/INSTALLATION.md), [configuration](docs/CONFIGURATION.md) | One tested sample-project path, safe troubleshooting and accurate platform limitations. |
| Architecture/security/threats | [architecture](docs/ARCHITECTURE.md), [security model](docs/SECURITY.md), this roadmap | Reconcile 8C helper/unsafe boundary with native results. The new [root threat model](THREAT_MODEL.md) summarizes assets/flows and links to detailed enforcement. |
| Permissions | [configuration](docs/CONFIGURATION.md), [MCP](docs/MCP.md), policy source | Add `docs/PERMISSIONS.md` when S02/S04 has real decision/grant semantics; distinguish existing boolean ceiling from proposed grants. |
| Sandboxing | [security limits](docs/SECURITY.md) | `docs/SANDBOXING.md` only after a prototype has an honest OS/support matrix and failure behavior. |
| MCP setup/compatibility | [agent integration](docs/AGENT_INTEGRATION.md), [MCP](docs/MCP.md), [client validation](docs/CLIENT_VALIDATION.md) | A consolidated `docs/MCP_COMPATIBILITY.md` is useful when fresh multi-client evidence exists; preserve version/binary scope. |
| CLI/developer tutorial | README, [contributing](CONTRIBUTING.md), [sample project](examples/basic-project/README.md) | Add a generated/checked CLI reference and compile-tested Rust API examples when interfaces stabilize. |
| Plugin/workflow tutorials | No executable plugin/workflow interface yet | Create `docs/PLUGIN_DEVELOPMENT.md` and a workflow tutorial only with E01/E02; current skills are untrusted data, not executable plugins. |
| Observability | [audit/security](docs/SECURITY.md), [audit source](crates/anvilyn-audit/src/lib.rs) | Add `docs/OBSERVABILITY.md` with actual local fields and exporter consent/redaction semantics when D06 exists. |
| Release/supply chain | [workflow structure](docs/WORKFLOW_STRUCTURE.md), [release validation](docs/RELEASE_VALIDATION.md), [checklist](docs/RELEASE_CHECKLIST.md), [signing](docs/RELEASE_SIGNING.md), [license review](docs/LICENSE_REVIEW.md), [notices](THIRD_PARTY_NOTICES.txt) | Prefer one release-process index over duplicating rules. A notice guide should retain exact provenance and target scope, not legal approval language. |
| Community/decisions | [contributing](CONTRIBUTING.md), [conduct](CODE_OF_CONDUCT.md), [reporting](SECURITY.md), [maintainer setup](docs/MAINTAINER_SETUP.md), [readiness](docs/MAINTAINER_READINESS.md) | Add `GOVERNANCE.md`, `MAINTAINERS.md` and contributor recognition only from confirmed roles/rights/contact decisions. |
| Delivery history | [roadmap](ROADMAP.md), [implementation plan](IMPLEMENTATION_PLAN.md), [tasks](TASKS.md), [changelog](CHANGELOG.md), [development log](docs/DEVELOPMENT_LOG.md) | Keep planned, locally implemented, tested natively and released states distinct. Link evidence rather than duplicating historical counts. |

## 10. Milestone order and acceptance gates

| Milestone | Scope / dependency | Completion gate |
| --- | --- | --- |
| **M0 — P0, current Milestone 8C** | Finish Windows audit privacy and read-only maintainer-readiness evidence. Preserve ten-tool runtime ceiling. | Reviewed isolated platform boundary, integration/failure tests, full local validation and separately recorded native Windows acceptance. Where native execution is unavailable, label implementation local and keep acceptance open. Contacts/settings/legal/signing decisions remain actual human gates. |
| **M1 — P0/P1, authority and assurance** | Freeze threat model; close MSRV evidence gap; design versioned subject/resource decision envelope and exact approvals. Depends on M0's stable storage contract. | Decision-table/abuse-case tests, documented trust roots, migration plan and independent review before enabling mutation authority. Existing read-only operation remains usable. |
| **M2 — P1, one runtime extension** | Select one concrete use case: protected local write, one network integration or one secret-backed adapter. Implement only its required grant/budget/broker controls. | Explicit operation-specific design, negative tests, OS support/limitations and no new uncontrolled action route. Do not enable all mutation families together. |
| **M3 — P2, dependable developer experience** | Config migration, safe diagnostics, real tutorials, compatibility matrix, measured performance and opt-in local observability. | Examples execute, supported versions are tested, no telemetry-by-default, documented baselines and actual user-facing errors. |
| **M4 — P3, optional ecosystem** | Isolated adapters, a small stable SDK, then workflows and delegation if real consumers justify them. Requires M1/M2 authority/termination contracts. | Malicious-adapter and cross-agent tests, bounded scheduler/cancellation, permission revocation and supported public API policy. No framework rewrite. |
| **M5 — P4, research** | Tamper-evident audit anchors, stronger OS backends and reproducible-build improvements. | Reproducible experiments, narrow claims, external review and an owner decision before productizing. |
| **Release track — P0 blockers, P2 tooling** | Notice/legal response and maintainer contacts start now; target SBOM, repeatability/provenance/signing design proceed when relevant. Runs alongside milestones without granting publication authority. | All final release criteria below, expected publisher identity and separate explicit authorization for signing/upload/tag/publication/deployment. |

Priorities can be revised using observed incidents, measured performance or real contributor needs. Completion of a phase does not make later features mandatory. Stop adding capability surface when its maintenance burden exceeds a demonstrated user problem.

## 11. Risk register

| Risk / priority | Evidence or trigger | Mitigation and remaining owner decision |
| --- | --- | --- |
| Windows audit privacy overclaim — **P0** | Historical native report explicitly records `private_acl_enforced=false`; current8C source has actual native enforcement evidence in the validation report. | Native adversarial acceptance of exact new code; preserve exact source/run scope and broader-platform limits. |
| Unsafe platform boundary regression — **P0** | Local Windows FFI helper is an exception to application unsafe prohibition. | Tiny safe API, owned handles, ABI/error/cleanup review, denied unsupported states and native tests; independent specialist review before stronger claims. |
| Cross-user protection confused with same-user sandbox — **P0** | Process retains account permissions; same SID/administrator can alter ACLs/history. | Explicit threat boundary; dedicated account/OS isolation for stronger needs; no sandbox certification claim. |
| Reporting route/maintainer availability gap — **P0** | GitHub private reporting disabled; security/conduct recipients unspecified. | Owner supplies accountable people, enables/tests real route when authorized and updates accurate instructions. |
| Incomplete license/notice evidence — **P0 release** | Two remaining winapi GNU collection gaps; two verified supplements, combined/alternative expressions and target mapping require review. | Exact-source provenance, final distribution review and legal/maintainer decision. Preserve MIT pending any authorized change. |
| Source/evidence drift — **P0** | Historical CI and client digests predate current changes. | Tie each claim to source and final bytes; current source uploads/native CI are approved, while publication remains separately prohibited. |
| Approval/identity confused deputy — **P1** | General per-agent grants/approval state do not exist yet. | S02/S04 before sensitive tools; exact subject/resource/parameter binding and revocation tests. |
| Secret disclosure through allowed content — **P1** | Hard exclusions and line heuristics cannot recognize all copied secrets. | Owner-selected safe roots, provenance, minimal returned content and synthetic regression cases; no complete DLP promise. |
| Audit exhaustion/corruption availability — **P1** | Capacity/tail failure blocks operations; no recovery/rotation command. | Explicit no-deletion owner archival/recovery design and failure diagnostics; do not weaken fail-closed behavior. |
| SSRF/ambient credentials in a future integration — **P1** | Owner Git import syntax checks are narrower than connection policy; no generic broker exists. | Keep boundary explicit; broker address/redirect/TLS/proxy policy and reference-only secrets before automated networking. |
| Resource or cancellation escape — **P1** | Admission permits/selected subprocess deadlines do not enforce all CPU/memory/time/process limits. | Structured budgets and OS support report; test worker/process-tree termination. |
| Unsupported compiler/client claim — **P1** | Rust 1.89 passed local macOS workspace tests and Windows cross-checks; hosted Ubuntu/Windows MSRV jobs passed at the recorded acceptance revision. Client evidence remains version scoped and largely discovery only. | Dedicated compiler matrix, full client scope labels and deliberate version policy. |
| Ecosystem expansion exceeds maintainers — **P2/P3** | Executable adapters/workflows/SDK create ongoing version and security obligations. | Demand-led optional modules, small stable APIs and one extension at a time; record real staffing before commitments. |
| Forged authenticity/tamper claim — **P2/P4** | Hashes/lockfiles/private logs do not prove publisher identity or an external audit anchor. | Expected-identity provenance/signing and independent checkpoints only after custody/trust design; no certification claim. |

## 12. Release-readiness criteria

A public release requires evidence for each applicable item, not only a passing build:

- Reviewed exact source and final artifact digests, complete candidate inventory and no unexplained dirty-source substitution.
- Full formatting/check/strict Clippy/Rust/script validation; native Linux/macOS/Windows scope recorded; new Windows audit privacy executed and accepted on its actual implementation.
- Current advisory check with tool/database revision and reviewed dependency/notice/target inventory; resolved required attributions and recorded human license review.
- Real private security reporting with accountable responders/notifications, a real conduct contact and a support/security response policy maintainers can sustain.
- Actual owner-approved branch/CI governance, clear bypass/release responsibilities and no untrusted workflow access to release secrets.
- Declared MSRV tested or deliberately corrected, supported configuration/version migration policy, and version-scoped MCP/client acceptance for the claimed clients.
- Documented residual hard-link/same-user/client-provider/prompt-injection limits, audit exhaustion recovery expectations and no OS sandbox promise without evidence.
- Chosen publisher identity, verification policy, credential/custody/recovery decisions and final-byte signing/provenance plan appropriate to distribution; independent security assurance scoped honestly.
- Working quick start, examples, troubleshooting, changelog and final extracted notices/guides.
- Explicit authorization for the exact signing, tagging, uploading, publishing or deployment actions. **Source uploads and internal native-verification artifacts are authorized; signing, tagging, public release artifacts, publication and deployment remain prohibited.**

Funding enrollment, executable plugins, orchestration and every research module are not prerequisites for a useful initial read-only release. Safety, maintainability, evidence and accountable release ownership are.


## Native foundation acceptance update

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. The selected policy/DX increment is implemented in the next-generation plan: actual security inspect/explain, a tested no-model tutorial, a compile-tested Rust example and measured local performance. Advanced proposals remain staged.
