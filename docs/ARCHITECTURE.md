# Architecture

ANVILYN is a local process, independent of any AI model provider. One MCP client starts one STDIO server process for an owner-selected project configuration. Multiple clients may start separate processes; the local audit file uses process-level locks.

## Crate responsibilities

| Crate | Responsibility | Depends on project crates |
| --- | --- | --- |
| `anvilyn-core` | Strict configuration, shared errors, fixed capability ceiling, lifecycle types | none |
| `anvilyn-policy` | Authorization, exclusions, capability-relative file reads/listing | core |
| `anvilyn-context` | Manifests, bounded tree/search, restricted Git inspection | core, policy |
| `anvilyn-skills` | Untrusted skill metadata, validation, owner installation, receipts | core, policy |
| `anvilyn-storage` | Private bounded JSONL append/query and file locks | windows-security on Windows |
| `anvilyn-windows-security` | Isolated safe facade over Windows protected-DACL creation and retained-handle validation | none |
| `anvilyn-audit` | Fixed metadata schema and known-operation filtering | core, storage |
| `anvilyn-mcp` | Runtime assembly, central invocation dispatch, rmcp handler | core, policy, context, skills, audit |
| `anvilyn-cli` | Command parsing, owner flags, signal/STDIO hosting, diagnostics | application modules |

The graph is acyclic. Context and skills cannot grant permissions; the runtime owns authorization and audit dispatch. There is no external database service. JSONL avoids a database dependency for the small, bounded audit workload.

## Invocation flow

1. The CLI loads and validates owner-selected configuration.
2. Runtime initialization opens the root capability and private audit storage, records startup and marks health ready.
3. rmcp handles transport and either the legacy initialization handshake or current per-request metadata. Tool discovery reflects effective authorization.
4. Each dispatched invocation records a start marker, checks authorization and validates typed arguments, then calls the module.
5. A terminal outcome is appended before returning the result. An audit failure fails closed.
6. Shutdown marks lifecycle stopped and records the runtime stop. The hosting layer closes the transport and handles termination.

Resources and prompts reuse `project_context` dispatch. They do not create another file-access route. Audit storage is an internal write capability; there are no MCP file-write, shell, network or skill-install tools.

## Resource bounds

Configuration bounds depth, examined entries, per-file bytes and result counts. Tree results mark truncation. Search uses literal matching over permitted UTF-8 files, omits sensitive-looking lines and caps each excerpt. This heuristic is deliberately conservative and incomplete.

Git inspection uses a fixed internal Git invocation with bounded output and time. It does not expose a command runner. Repositories needing unsupported metadata layouts fail with a structured error. See the security guide for the trust boundary and current restrictions.

Health describes this process's initialization state. `status` is not a discovery mechanism for another daemon. No socket, server port, background task scheduler or hosted service is introduced in v0.1.

## Windows audit boundary (Milestone 8C, local implementation)

The original eight application crates retain `unsafe_code = "forbid"`. A ninth workspace crate isolates Windows SDK calls behind `PrivateAudit::open`, `file` and `verify`; its documented FFI module is the only unsafe exception. Storage retains the validated root/directory/file handles and revalidates after acquiring its OS lock before reads and appends. No unrelated runtime or capability architecture changed.

See [Windows audit security](WINDOWS_AUDIT_SECURITY.md) for the exact owner-only DACL, error paths, token handling and limits. This implementation passed source-bound native Windows/Linux acceptance; see the 8C report for the exact revision and supported scope. The [threat model](../THREAT_MODEL.md) distinguishes application authorization from OS isolation.

## Explainable capability policy

`Policy::explain_capability` is the pure fixed-text capability evaluator consumed by `authorize`. Owner CLI security commands load validated policy without constructing Runtime or audit storage. They do not execute tools, validate a target resource, change grants or probe another process. All real invocation checks/audit remain unchanged. The compile-tested `anvilyn-policy/examples/explain.rs` demonstrates the current pre1.0 API. See CLI_REFERENCE.md and the next-generation plan.

## Structured Doctor diagnostics (local continuation)

A private CLI doctor module loads the existing strict configuration, constructs Policy for precise boundary/exclusion diagnostics, resolves an optional external Git candidate without executing it and exercises actual Runtime initialization/shutdown. Runtime retains its own validation and all existing fail-closed audit checks. Findings contain fixed text and safe error categories; no policy/ACL/history repair exists. The successful health object is an initialization snapshot, not daemon/client discovery; shutdown audit failure forces ready=false. No new crate, dependency, unsafe code or MCP capability was added.

## Bounded policy simulation

The policy crate's typed SimulationRequest/SimulationReport API evaluates1–128 named capability requests through the existing explain_capability/authorize decision function. The CLI performs bounded strict JSON deserialization and owner-confined file/stdin reads before calling the pure method. Dispatch returns before Runtime creation, preserving the audit/MCP/storage separation. No workflow/approval engine is added; unsupported requests are denied and resource/runtime conditions remain explicitly unassessed. See [policy simulation](POLICY_SIMULATION.md).

## P1.3 native acceptance evidence

Implementationc38cb76 passed actual Linux/Windows/Mac source checks, Windows ACL/storage and downloaded native candidates. Pure simulation still reuses the authorization evaluator and returns before Runtime; Doctor retains real lifecycle/audit behavior. No architecture/dependency/public API/security boundary/workflow change was needed for CI. A source-bound inventory and actual runner/command/artifact records are versioned. Documentation follow-up leaves product code/tests/examples unchanged. See ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

## P1.5 verification path

The optional source-only client_protocol relay sits between an owner-controlled synthetic client configuration and the unchanged real MCP executable. It observes bounded allowlisted metadata and retains exclusive per-transport evidence; it is not part of normal runtime assembly, authorization or audit storage. Real installed-client results are version/OS/scenario scoped. Native CI exercises the server/relay on its actual host, while external-client trust/authentication and human release decisions remain separate. No new runtime capability, permission or registry dependency is added to the Cargo graph.

## P1.6 owner onboarding path

CLI-only client_preview validates a real selected Config/Policy and serializes a native entry using the actual executable and absolute config arguments. It returns before Runtime/client/server assembly. CLI-only onboarding wraps Doctor's actual local lifecycle and additive effective capability decisions, with config-bound argument arrays and explicit unassessed scopes. No new MCP tool, provider, execution authority, dependency, unsafe code or personal-settings adapter is added. The synthetic project is exercised through the real STDIO runtime; native candidate verification independently exercises previews/onboard from the downloaded binary. See ONBOARDING.md.

## P1.7 context selection and receipts

The context crate owns typed planning/receipt views and sanitized-line SHA256. Policy owns confined I/O, a shared ReadBudget charged even on partial failures, and DirectoryAttempt counts retained on errors. The existing sha2 workspace dependency is reused; the lockfile gains an edge without a new registry package/version. CLI hosts context plan/verify in the existing Runtime project_context owner operation, preserving mandatory audit and stored operation compatibility. No new MCP schema/tool or execution ceiling is added. Verification reauthorizes current reads and validates bounds before accessing sources; input receipts carry no authority. Full JSON is bounded64KiB; consumed source data is bounded4MiB plus one final global probe, directories1024 entries plus one probe, candidate files256. Sanitized hashes normalize hidden/control/line-ending data and do not prove raw identity, authenticity, atomicity or object lineage. See CONTEXT_PLANNING.md for exact behavior and limits.

## P1.8 audit owner path

Separate storage OwnerStore opens existing-only private handles and uses the same fs2 bounded active-file lock. Health snapshots at most16MiB without creating storage; audit-layer typed Record decoding scans the whole snapshot, never emits raw bodies and distinguishes preservation from record validity. Owner recovery requires a private create-only byte snapshot and intent, sync/readback/security/original checks immediately before in-place reset, then a new four-field audit_recover event. It leaves the active object identity unchanged so retained normal append handles remain safe. Fault checkpoints exercise pre/post-reset uncertainty without production retries or rollback. Windows access modes are isolated in existing FFI; normal runtime stays append-only, owner health read-only, explicit recovery existing-object read/write. No new unsafe application code or registry package; storage reuses serde/sha2 and tests reuse fs2. CLI checks real Config/Policy/audit_recent plus write consent outside Runtime bootstrap so corrupt/full logs remain diagnosable. All other Runtime paths and the ten-tool MCP ceiling remain unchanged. Not an atomic transaction over whole tool invocations; pause sessions before recovering.

### P1.9 selected offline evidence

The owner CLI dispatches `audit verify` before Runtime construction, loads the actual Config/Policy and enforces `audit_recent`. `anvilyn-storage::OwnerStore::selected` validates explicit unique selection and reads the complete bounded set under one shared active-file lock through existing platform-private handles. Existing archive readers are reused as lock-held helpers; legacy single-source health/recovery semantics stay intact. Active storage remains the security/lock anchor even when only archives are selected. Per-source16MiB/total32MiB/source-count16 bounds limit memory/I/O before accepting evidence; storage failures withhold all partial results.

`anvilyn-audit` shares strict full-history record counting with health, separating receipt/raw preservation from schema validity. The report exposes only ordinal kind/size/count/integrity and fixed findings/limitations, never identifiers/digests/raw fields. Unknown/corrupt records are counts, not echoed parser errors. Native Python verification uses an independent exact JSON schema/types and independently derived synthetic source counts; it exercises the actual extracted candidate. No new dependencies/unsafe APIs/MCP capability/network or mutation path is added. No imported-evidence trust policy, cross-source merge/order/chain/authenticity guarantee exists.
