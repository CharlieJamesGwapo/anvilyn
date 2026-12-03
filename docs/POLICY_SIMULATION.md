# Bounded policy simulation

`anvilyn policy simulate <workflow>` evaluates a bounded JSON list of requested capabilities against the current owner policy. It does not execute tools or workflows, construct Runtime, invoke MCP, run Git, contact a provider or append audit records. The public `Policy::simulate(&SimulationRequest)` uses the same `explain_capability` evaluator as `authorize`; it performs no I/O itself.

```sh
anvilyn --config anvilyn.toml policy simulate workflow.json --json
```

An existing valid configuration is required, either --config or ./anvilyn.toml. Unlike older inspection commands, simulation never substitutes default grants for a missing file. It checks config/root/exclusions through the existing loaders and Policy constructor. It does not inspect or repair an existing audit store, including an insecure/corrupt store.

## Strict request format

```json
{"schema_version":1,"steps":[{"capability":"project_inspect"},{"capability":"project_tree"}]}
```

Only these fields are supported. Unknown or duplicate fields, other schema versions, incomplete JSON/trailing content, arguments, paths, commands, URLs, dependency/import declarations and approval assertions fail closed. Input is at most64KiB, with1–128 steps and1–64 ASCII lowercase/underscore bytes per capability. Steps retain their order and repetitions; no dependency ordering or resource semantics are implied. Unknown names are denied, not added to the configuration or echoed back. Empty/malformed/unbounded requests produce a safe invalid_input error without a partial report.

A file argument is a confined project-relative path, without `./`, `..`, absolute paths or Windows prefixes/backslashes. The existing Policy reader enforces file_read, hard exclusions, configured exclusions/max_file_bytes, no-follow component access, regular-file type and nonblocking opens. The input must satisfy both the configured file bound and64KiB. Reading a request file is an owner CLI input operation, not a tool invocation; it cannot bypass the current file-read policy. Forbidden or missing files fail closed.

`-` reads at most64KiB plus one rejection byte from stdin. This supports simulating a policy with file_read=false without reading a workflow file. It waits for the owner to supply input/EOF and is not a network-input service. Use only local config/root storage for offline requirements; filesystem probes on owner-selected network mounts can cause OS network activity. The program makes no explicit network requests.

## Report and exits

Default output is pretty JSON; --json is compact JSON. Schema1 includes simulation=true, scope=capability_gate_only, ordered decisions, summary, safe policy constraints and not_assessed. Each decision has its zero-based index, known capability name (null for unknown), allowed/denied label, the existing fixed-text authorization decision, missing_permissions and fixed remediation. Arbitrary input text, project/config/workflow/root paths, exclusion patterns and environment values are not included. Known operation names intentionally remain visible.

- Exit0: all capability gates allowed. This is not permission to execute a later action.
- Exit1 with a report: one or more capability gates denied. Stdout contains the full report; stderr contains the existing safe permission_denied error. Consumers must check the exit status as well as JSON.
- Exit1 without a report: invalid request, unavailable/invalid config, invalid policy or failed input read. --json gives a safe error code/message on stderr. No partial decisions are reported.
- Exit2: CLI usage/argument error; Clap help is separate from diagnostic report serialization.

Missing grants are reported as capability_grant, file_read or git_inspect according to the actual first applicable gate. An unknown operation has no grant that could enable it under the current ceiling. No suggested change is applied.

Approval requirements for writes/execution remain configured and cannot be disabled. There is no approval engine or supported sensitive execution operation: approval_model=not_implemented, approval_granted=false, summary.approval_required=0. Known read-only tools have approval_required=false; unknown operations have null. Unsupported writes/shell/network remain denied, not approval-required. A field claiming approval is invalid input; no simulation can manufacture or bypass approval.

## Distinct boundaries

| Concept | What it establishes |
| --- | --- |
| security inspect / security explain | Inspect configured known-tool gates or explain one gate; no runtime/audit initialization |
| policy simulate | Evaluate a validated bounded request list through those same gates; no execution, grants, or approval transitions |
| actual authorization | Invocation rechecks policy; a simulation result is not a token, durable grant or cached permission |
| runtime execution | Validates tool inputs/resources and actual access/integration/audit state; may fail after a simulated allow |
| human approval | Not implemented as an approval lifecycle; configuration safety requirements are not proof a human approved an action |
| doctor | Checks actual initialization/shutdown and audit writes; not a no-write simulation |

Not assessed: resources, tool arguments, execution, workflow dependencies, audit readiness, integration availability, MCP connections and human approval. In particular, an allowed git_inspect request neither searches for nor runs Git. Configured constraints/exclusion counts describe restrictions that remain in force; actual resource exclusions are not evaluated without resource inputs.

## Security and verification

No new tools, authority, network client, dependency or unsafe code are introduced. Simulation itself makes no filesystem mutations or permission repairs. Reads can update OS access metadata; operators may separately redirect stdout. This is application-level policy inspection, not an OS sandbox or protection from same-user/admin attackers. No remote-client compatibility or eventual execution guarantee is asserted.

Rust API tests compare literal restrictions and actual authorize parity for every known capability. CLI tests cover valid/invalid/bounded/unknown/denied requests, missing/invalid/conflicting policies, stdin with reads disabled, exact serialization/exits, preserved files/corrupt audit, no-follow confinement and the real example. A macOS-only test executes the binary with OS-denied network/writes/other-program execution. That harness is not product sandboxing; Linux/Windows execution has distinct acceptance status in the P1.2 report.

See the [tested example](../examples/policy-simulation/README.md), [configuration](CONFIGURATION.md), [security](SECURITY.md) and [troubleshooting](TROUBLESHOOTING.md).

## P1.3 security acceptance

The existing implementation and tests are preserved. Fresh Mac execution covers actual allow/deny/unknown/bounds/object-only parsing, no-write/redaction/exits and the OS-denied network/write/other-execution harness. The optimized binary also passes repeated-JSON and invalid-input contracts. A genuine approval-required transition is unavailable because no approval engine exists; only refusal of unsupported/claimed-approval requests is tested. Current-source native Linux/Windows and Windows ACL acceptance remain BLOCKED, distinct from passed foreign compilation checks. Exact evidence: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.
