# Current P1.5 installed-client observations

Clean source `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`, macOS ARM64,2026-12-03 (Asia/Manila). Actual server executable SHA256 `d8694de0ef7fa113b0c0692bcf37c4bce15f830579530d3283bd1cf7144abe92`. [Full P1.5 report](../ANVILYN_P1_5_CLIENT_MAINTAINER_ACCEPTANCE_REPORT.md) and [scoped source/client evidence](validation/2026-12-03/p1-5/c0388d9/clients/client-acceptance-summary.json) retain commands/versions/entrypoint hashes, original failures and per-transport metadata.

| Client | Observed current scope | Limits |
| --- | --- | --- |
| Codex CLI0.144.6 app-server | Two clean sessions passed discovery, resource read, tool invocation, traversal/sensitive-file denial, secret-line redaction and audit metadata; client EOF/exit0, three runtime-stop records both | Relay exit0 records complete only in one session (3/3 vs2/3); second full-session snapshot remains incomplete. No model turn/UI/approval flow |
| Claude Code2.1.293 --bare | Two clean discovery sessions with exact ten read-only tools, health exit0 and runtime-stop audit | Invocation untested; relay closing record absent, termination unverified |
| OpenCode1.18.27 V1 --pure | Two clean discovery/runtime-stop/relay-exit0 sessions | Invocation, V2 and model/UI flows untested |
| Cursor | BLOCKED: not found in PATH or inspected standard app folders | No actual execution; example only |
| Gemini CLI0.72.0 | Workspace-only version/help and two health commands executed; default untrusted-folder policy suppressed STDIO, so no MCP initialization | Connection/invocation BLOCKED; no trust/security override or auth performed |

Actual metadata versions: Codex2025-06-18, Claude2026-07-28, OpenCode2025-11-25. OS-enforced network/personal read/write denial was calibrated before probes; configuration and provider-free child environments were isolated. No login/model/provider request or personal setting mutation. Per-transport UUID exclusive observation files support Codex's three actual transport pools; the original shared-file failures remain retained. A missing relay closing record is not converted to an exit0/EOF claim. Native Linux/Windows server/proxy CI remains distinct from installed-client testing. Human client acceptance remains unreviewed. [Procedure](CLIENT_TESTING.md).

The additional Gemini attempt used a documentation-dirty checkpoint with identical accepted binary/observer hashes; it is not a successful clean-source integration. Its test-only npm tree audit reported0 vulnerabilities, while optional keytar deprecation remains unresolved. No package was added to production dependencies or distributed. Exact [Gemini evidence](validation/2026-12-03/p1-5/c0388d9/clients/gemini-bootstrap/summary.json).

## Historical pre-P1.5 observations

The original document below is preserved as historical source/binary/version-scoped evidence; its hash and results are not substituted for the fresh P1.5 sessions above.

---

# Installed-client validation

These checks ran on macOS ARM64 on **2026-12-03 (Asia/Manila)** against the local release executable. They establish the specific connection, discovery and direct local operations below. They do not establish complete product compatibility or model-driven behavior.

The tested `target/release/anvilyn` SHA-256 was:

```text
feea5febf1e1a988e73052e854bae923aa818962f022497626baec3e199c2623
```

## Observed results

| Installed client | Tested entry point | Observed MCP revision | Connection and tool discovery | Further local operations |
| --- | --- | --- | --- | --- |
| Codex CLI 0.144.6 | `codex app-server --stdio` | `2025-06-18` | Verified; ten expected tools and one context resource | Resource read succeeded; direct `project_inspect` succeeded; direct traversal `project_tree` was denied |
| Claude Code 2.1.293 | `claude --bare mcp list` | `2026-07-28` | Verified; `server/discover` and `tools/list` returned ten expected tools | Tool invocation was not exercised through this client |
| OpenCode 1.18.27 | `opencode --pure mcp list` | `2025-11-25` | Verified; legacy initialization and `tools/list` returned ten expected tools | Tool invocation was not exercised through this client |
| Cursor | Not launched | — | Unverified | Configuration example only |
| Gemini CLI | Not launched | — | Unverified | Configuration example only |

No model turn, prompt-completion request or login was submitted. Codex direct operations used its local app-server API and an ephemeral isolated thread; they did not use a model to choose or execute tools. This validates the installed CLI's MCP backend, not its entire interactive TUI or desktop conversation flow. Claude Code and OpenCode results cover health/discovery commands only.

## Isolation and independent observation

Each client ran under a macOS `sandbox-exec` profile that denied all network operations. The final profile denied personal-home file contents except the current project workspace and the installed client binary trees; required ancestor-directory traversal remained available. This prevented provider and telemetry traffic regardless of application defaults.

The child environment was constructed from an explicit allowlist containing system paths, locale, temporary/configuration paths and traffic/update controls. Provider credentials were not forwarded. `HOME` was not repurposed. `CODEX_HOME`, `CLAUDE_CONFIG_DIR` and XDG configuration/data/cache/state paths pointed at retained synthetic fixtures under `work/client-validation/`. Codex analytics were disabled. Claude ran in `--bare` mode with nonessential traffic and claude.ai MCP connectors disabled; OpenCode ran with `--pure` and isolated XDG directories.

Only ANVILYN was configured. A transparent local STDIO proxy forwarded protocol bytes and recorded a fixed metadata schema: method names, recognized protocol versions, result/error presence, known tool names/counts and process outcomes. It did not retain arguments, project/resource contents, environment values or arbitrary response bodies. Client status output was corroborated by actual protocol responses rather than accepted as sufficient evidence by itself.

All recorded ANVILYN child PIDs had exited after the final checks. Fixtures, isolated product state and calibration attempts were retained; no personal configuration/history was removed or changed.

## Commands and evidence

Local evidence and replay helpers are retained under ignored `work/client-validation/`:

| Path | Purpose |
| --- | --- |
| `results.json` | Aggregate client versions, protocol revisions, tool counts, scope and binary/profile digests |
| `no-network.sb` | Final OS sandbox policy |
| `probe_helpers.py` | Explicit environment, sandbox launch and bounded own-process teardown |
| `mcp_metadata_proxy.py` | Transparent STDIO forwarding with metadata-only observations |
| `probe_codex_extended.py` | Actual app-server initialization, discovery, resource read and direct local tool/denial checks |
| `codex/schema/` | Schemas generated by the installed Codex binary |
| `codex/app-server-extended-probe.json` | Codex local API results without raw content |
| `claude/final-isolated-mcp-list.json` | Final Claude Code health command outcome |
| `opencode/final-isolated-mcp-list.json` | Final OpenCode health command outcome |
| `<client>/protocol.jsonl` | Independent MCP metadata observations, including retained calibration attempts |

The installed Codex binary generated its API schema using:

```sh
codex app-server generate-json-schema --out ABSOLUTE_FIXTURE_SCHEMA_DIRECTORY
```

The probe sent app-server `initialize` and `initialized`, then `mcpServerStatus/list`. It also used `mcpServer/resource/read`, an ephemeral `thread/start`, and two `mcpServer/tool/call` requests. It never sent `turn/start`. The generated local schemas determined method names and parameter shapes. See the [official Codex app-server reference](https://developers.openai.com/codex/app-server/) for those APIs.

Claude Code's health command did not consume the runtime-only `--mcp-config` configuration as expected for this installed version. The successful probe instead added one server at user scope inside the isolated `CLAUDE_CONFIG_DIR`, then ran health discovery:

```sh
claude --bare mcp add-json --scope user anvilyn SERVER_ENTRY_JSON
claude --bare mcp list
```

The exact executable, arguments and isolated paths are recorded in the local JSON evidence. Here “user scope” refers to the generated fixture configuration, not the account's personal Claude configuration. The [official Claude Code MCP guide](https://code.claude.com/docs/en/mcp) documents scope and health-check behavior; the installed `--help` confirms `--bare` disables keychain reads and other background integrations.

OpenCode's successful probe used:

```sh
opencode --pure debug config
opencode --pure mcp list
```

The resolved configuration contained one local ANVILYN entry and an empty external-plugin list. The installed 1.18.27 version uses the V1 `mcp.NAME` layout, as documented in the [official OpenCode V1 MCP guide](https://opencode.ai/v1/docs/mcp-servers/). The current [V2 guide](https://opencode.ai/docs/mcp-servers/) instead uses `mcp.servers.NAME`; do not apply the V2 example to the tested V1 installation.

## Version-specific OpenCode example

`examples/clients/opencode-v1.json` provides the tested V1 shape with replaceable absolute binary/config paths. Keep `opencode-v2.json` for V2 installations; that V2 example has not been exercised against an installed V2 client here.

## Remaining scope

Native Linux and Windows client execution, Cursor, Gemini CLI, model-selected calls, full interactive conversations, client-side approval UI and long-running/reconnect behavior remain unverified. Rust cross-target checks and server protocol tests are separate evidence and cannot fill those gaps.

Earlier command-line parsing attempts and over-restrictive sandbox profiles are retained in the local evidence. The final successful profile permits the directory traversal ANVILYN needs without permitting personal file contents. Those calibration failures must not be mistaken for successful client checks or silently discarded from a reproduction.

## P1.6 schema previews are separate from installed-client results

The P1.6 CLI emits native snippets for six named schemas without executing clients. Native tests validate serialization/path binding, trust defaults and no audit/settings writes. These checks do not extend the version/OS/operation-specific P1.5 observations above. Cursor availability/current documentation, Gemini workspace trust, broader invocation/UI/reconnect flows and incomplete relay teardown scopes remain unverified or blocked as recorded. See ONBOARDING.md and the P1.6 report for source-bound server/CLI execution only.
