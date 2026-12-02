# MCP interface

ANVILYN uses the official [Rust MCP SDK (`rmcp`)](https://github.com/modelcontextprotocol/rust-sdk) with STDIO transport. There is no HTTP listener. Launch the installed executable with an absolute config path:

```sh
anvilyn --config /absolute/project/anvilyn.toml mcp
```

The SDK handles transport framing and compatibility across protocol revisions. Process-level tests exercise the legacy `2025-11-25` initialization handshake and the current `2026-07-28` per-request metadata flow. These are different startup models; an SDK version or a successful protocol probe does not prove compatibility with every client.

STDIO uses newline-delimited JSON-RPC messages, as defined by the [MCP transport specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio). Do not add banners or print diagnostics to stdout. Diagnostics go to stderr; `--json` does not turn the protocol stream into CLI output.

## Tools

| Tool | Parameters | Result |
| --- | --- | --- |
| `project_inspect` | `{}` | Selected manifest metadata, technologies, root and exclusions |
| `project_tree` | `path` default `.`, `depth` default `3` | Filtered entries and truncation metadata |
| `project_search` | Required literal `query`; `path` default `.`, `limit` default `20` | Path, one-based line and bounded excerpt matches |
| `project_context` | `{}` | Project inspection, bounded tree and permitted Git summary |
| `capabilities_list` | `{}` | Fixed ceiling and effective allow/deny decisions |
| `capabilities_inspect` | Required known `name` | Effective policy decision for one capability |
| `skills_list` | `{}` | Untrusted metadata, validation errors/warnings and duplicates |
| `skills_validate` | `{}` | Catalog-wide validation report |
| `git_inspect` | `{}` | Policy-visible status, bounded changes and branch metadata |
| `audit_recent` | `limit` default `20` | Newest-first metadata-only records |

Input objects reject unknown fields. Inbound STDIO frames are capped at 64 KiB; runtime tool-argument JSON is separately bounded to 8 KiB. Tests send oversized and malformed frames and confirm that a following valid request remains usable. Invalid frames may be discarded rather than receiving a normal tool response. Paths must be project-relative, portable and non-symbolic. Tree depth and search/audit result counts may not exceed configured ceilings; lower ceilings can make a tool's nominal defaults invalid, so pass explicit parameters when narrowing them.

Search queries must contain 1–256 bytes without control characters. Search uses plain substring matching; it does not evaluate regex or commands. Sensitive-looking lines are omitted before matching. This does not guarantee that every secret in an allowed file is recognized.

Tool discovery lists only authorized tools. Every invocation rechecks policy and records audit outcomes centrally. Operation failures return structured tool errors with a stable `error.code` and safe `error.message`; an unknown tool is a JSON-RPC method-not-found error. Arbitrary error payloads, raw Git stderr and file contents are not included in diagnostics.

Tool metadata declares read-only behavior. Internal audit writes happen for invocations, so read-only does not mean the process performs no local writes. No tool grants permissions, changes configuration, installs skills, executes a shell, writes project files or makes network requests.

## Resources and prompts

`resources/list` exposes `anvilyn://project/context` when `project_context` is authorized. `resources/read` returns its bounded JSON snapshot as text.

`prompts/list` exposes `project_review` under the same authorization. `prompts/get` accepts no arguments and returns a review request labeling project context as untrusted data. Both routes use the same audited `project_context` operation as the tool. Unknown resource URIs, prompt names and unsupported arguments are rejected.

Discovery is a bounded single page. Nonempty pagination cursors are not supported and return invalid-parameter errors. No resource subscription or list-changed notification implementation is claimed.

## Protocol flows and manual probes

Use the flow matching the client's protocol revision. The [current versioning specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) distinguishes per-request metadata from the older connection-scoped initialization handshake.

### Legacy: 2025-11-25

The client sends `initialize`, receives the negotiated version/capabilities, and sends `notifications/initialized` before ordinary tool requests. For example, send each JSON object as one newline-delimited message:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"local-probe","version":"1"}}}
```

After the successful response:

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"project_tree","arguments":{"path":".","depth":2}}}
```

The legacy lifecycle is documented in the [2025-11-25 specification](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).

### Current: 2026-07-28

A current client carries version and client capabilities in `_meta` on every request. It does not first send the legacy `initialize` handshake. The following direct `tools/list` request matches the flow exercised by the process-level test:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"local-probe","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}}
```

For a tool call, `_meta` belongs to the request parameters alongside `name` and `arguments`, not inside the tool's argument object:

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"local-probe","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}},"name":"project_tree","arguments":{"path":".","depth":2}}}
```

The current specification also describes optional discovery and dual-era fallback. Let a compatible MCP client handle that logic; do not assume legacy initialization is required for current requests. Source: [2026-07-28 STDIO binding](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio).

Close server stdin to signal portable shutdown. A response to `tools/list` alone does not verify policy denial, shutdown, stderr separation, resources or prompts. See [integration configuration](AGENT_INTEGRATION.md) and [verification tasks](../TASKS.md) for the broader checks. Native client products remain unverified until tested individually.
