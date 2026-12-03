# Maintainer client acceptance procedure

Use a trusted source checkout and a freshly built ANVILYN executable. Default client configurations should launch ANVILYN directly; `scripts/client_protocol.py` is optional verification instrumentation for controlled synthetic projects only. It does not add runtime capabilities or make a client compatible.

## Record the actual scope

Record source commit/dirty status/full source inventory, host OS/architecture, compiler/build command, executable SHA256, real installed client version and executable digest, configuration/profile hashes, exact command/exit, test time, expected tool names and sanitized protocol observations. Rebuild/retest after source or client upgrades. Preserve the failed attempts as well as the final successful evidence.

| Scope | Required observation |
| --- | --- |
| Availability | Actual installed executable/version; absence is BLOCKED, not a pass |
| Connection | Successful initialize or supported server/discover request/response observed at the real server |
| Discovery | Actual client request and response containing the exact ten ANVILYN tool names with read-only annotations; count alone is insufficient |
| Invocation | A real supported client entry point returns the expected synthetic result; server-only protocol calls do not qualify as named-client invocation |
| Denial | Actual client call is rejected by ANVILYN with the expected fixed permission_denied code |
| Audit/redaction | The real client retrieves success/denial metadata; synthetic secret arguments never appear in audit/evidence |
| Shutdown | Record actual client termination mode and child exit; do not equate forced termination with clean EOF |
| Repeated connection | Fresh independent sessions repeat connection/discovery; this does not establish in-session automatic reconnection |
| Broader acceptance | Human review of intended client/version/platform, model-selected calls and approval UI; not inferred from the above |

## Safe local execution

Use fresh retained synthetic fixture/configuration directories, an explicit child environment with no provider credentials, no model/prompt requests and no authentication flow. Keep the real HOME unchanged. Redirect only each client's documented configuration location to the fixture. Do not modify global/personal client settings. OS isolation must deny network traffic and personal data reads/writes; verify denial with a synthetic protected canary and a reachable local test listener before launching clients. Record the actual profile/hash and any exceptions for installed binaries, task files and ancestor traversal. Environment switches alone are not a network sandbox.

P1.5 uses macOS sandbox-exec for owner-run client probes. It is not available as the same isolation mechanism on Linux/Windows. Hosted server/proxy tests are cross-platform; actual named-client execution on those hosts requires an appropriate separately verified isolation procedure and installed clients. Do not represent native server CI as named-client CI.

Configure the verification relay as the client's local STDIO server, with fresh absolute paths:

```text
/usr/bin/python3 /absolute/source/scripts/client_protocol.py --binary /absolute/source/target/release/anvilyn --config /absolute/synthetic-project/anvilyn.toml --log-directory /absolute/fresh-evidence/transports
```

The observer forwards valid protocol bytes unchanged and records allowlisted method/version/tool names, bounded counts, response/error presence and known denial codes. It never retains arguments, content, resource URIs, arbitrary error messages, correlation IDs, environment values or unknown names. Unknown values become `other`; that is not proof of a known protocol version. Each transport creates a fresh UUID-named exclusive log inside the selected directory; this supports clients with multiple independent MCP transports without overwriting or appending history. `--log PATH` remains available for a single transport and fails if that file already exists. Both forms reject link/reparse paths through shared release helpers and use0600 for files on POSIX. Windows logs rely on their owner-controlled fixture directory; this helper does not promise the audit store's protected DACL policy for evidence logs.

Per-transport limits:1MiB per line,2MiB metadata log,128 pending requests/128-character IDs and2048 protocol records. The trusted outer probe bounds the number of client launches; the directory is retained without automatic pruning. Invalid/duplicate/nonstandard JSON, unmatched/duplicate IDs, incomplete responses or observation failures produce nonzero exit and cannot establish successful acceptance. The relay retains only its own child, closes/waits/kills that child when necessary and restores signal handlers. Per-request/overall client deadlines belong to the outer probe; an idle valid MCP session has no wall-clock limit in the relay. Preserve `observation_failed` and nonzero results. Do not turn instrumentation failure into a compatibility pass or weaken server security to satisfy a client.

For Codex app-server, use the installed binary's generated schema to verify request shapes. P1.5 exercises direct local backend calls without turn/start. Claude --bare mcp list and OpenCode --pure mcp list provide health/discovery evidence; they do not expose a tested no-model tool-invocation interface here. Consult the version-scoped [client evidence](CLIENT_VALIDATION.md), [Claude MCP documentation](https://code.claude.com/docs/en/mcp), [Claude CLI reference](https://code.claude.com/docs/en/cli-reference) and [OpenCode V1 guide](https://opencode.ai/v1/docs/mcp-servers/). V2 configuration is separate and remains untested unless actually installed/executed.

## Reproduction checks

Run `python3 -m unittest discover -s scripts/tests -p test_client_protocol.py -v` after building the native CLI. The suite includes real server forwarding/log-failure cleanup and synthetic adversarial metadata tests. Those tests verify the observer and actual server, not an installed named client. Shared CI/native profiles execute them with the built binary explicitly selected.

## Gemini policy gate

A client health command can exit0 while deliberately suppressing every configured server. P1.5 workspace-only Gemini0.72.0 did this for a fresh untrusted folder; no actual MCP exchange occurred. GEMINI_CLI_HOME isolates task state without repurposing real HOME. Leave trust/approval/security controls at their defaults under the current prohibition on security-setting changes; do not use a trust override merely to make verification green. Record this as BLOCKED until an owner explicitly authorizes the intended fixture trust decision. Package bootstrap integrity/audit and any deprecation warnings are separate validation-tool evidence, not production Cargo dependencies or full bundled-client assurance.
