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
