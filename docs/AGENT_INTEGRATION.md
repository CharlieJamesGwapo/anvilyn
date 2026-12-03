# Agent integration over STDIO

All integrations use the same local MCP server. ANVILYN requires no model-provider credential. Each client controls its own model connection, tool approvals, workspace trust and handling of returned project content.

These are configuration examples checked against official documentation during development on 2026-12-03. Selected installed clients have now completed actual connection/discovery checks; [CLIENT_VALIDATION.md](CLIENT_VALIDATION.md) records exact versions and limits. Cursor, Gemini CLI and the OpenCode V2 example remain unverified. Confirm syntax against your installed client version.

Replace `/absolute/path/to/anvilyn` and `/absolute/project/anvilyn.toml` with real absolute paths. On Windows use `C:/absolute/path/anvilyn.exe` or correctly escaped backslashes. Merge only the relevant entry into existing client settings; do not overwrite unrelated settings. Do not add secrets to these examples.

## Preview before editing settings

Use `anvilyn --config ABSOLUTE_CONFIG client preview CLIENT --json` for codex, claude-code, cursor, gemini-cli, opencode-v1 or opencode-v2. The response is a JSON envelope: merge only the decoded native snippet/relevant configuration entry after reviewing scope and installed-version syntax. Preserve unrelated entries and trust/approval controls. Preview uses the running executable and selected real configuration, validates current config/policy, and never reads/writes personal settings, initializes audit or starts clients. Successful output intentionally includes local paths. See [guided onboarding](ONBOARDING.md). `onboard` performs actual Doctor startup/shutdown and private audit writes; it does not certify connectivity.

Official schema references were reviewed again for P1.6. The prior Cursor documentation URL redirected to a different product; its historical command/args example remains explicitly unverified. Gemini trust-policy blocking and OpenCode V2's untested installed-client status remain unchanged. No new named-client qualification is inferred from a generated snippet.

## OpenAI Codex

Add an entry to the Codex `config.toml` selected by your installation:

```toml
[mcp_servers.anvilyn]
command = "/absolute/path/to/anvilyn"
args = ["--config", "/absolute/project/anvilyn.toml", "mcp"]
```

Codex documents local commands and argument arrays under `mcp_servers`. Review its MCP tool policy in addition to ANVILYN's allowlist. Source: [official Codex MCP documentation](https://developers.openai.com/codex/mcp/).

An editable snippet is in `examples/clients/codex.toml`.

## Claude Code

Register a local STDIO server using the CLI:

```sh
claude mcp add --transport stdio anvilyn -- /absolute/path/to/anvilyn --config /absolute/project/anvilyn.toml mcp
```

The `--` separates Claude Code's own flags from the server command. Check connection status in Claude Code before invoking a project tool. Team-shared configurations require the client's project trust/approval flow. Source: [official Claude Code MCP documentation](https://code.claude.com/docs/en/mcp).

Alternatively merge `examples/clients/claude-code.json` into an appropriate `.mcp.json` after reviewing scope and trust.

## Cursor

Merge this entry into the project's `.cursor/mcp.json` (or the appropriate global settings file for your installed version):

```json
{
  "mcpServers": {
    "anvilyn": {
      "command": "/absolute/path/to/anvilyn",
      "args": ["--config", "/absolute/project/anvilyn.toml", "mcp"]
    }
  }
}
```

This follows the documented command/args STDIO configuration. Source: [official Cursor MCP documentation](https://cursor.com/docs/context/mcp). That documentation URL may redirect; confirm the settings location for the product version you use. An editable copy is in `examples/clients/cursor.json`.

## Gemini CLI

Merge the server under `mcpServers` in the Gemini CLI `settings.json` selected by your configuration scope:

```json
{
  "mcpServers": {
    "anvilyn": {
      "command": "/absolute/path/to/anvilyn",
      "args": ["--config", "/absolute/project/anvilyn.toml", "mcp"],
      "trust": false
    }
  }
}
```

The client-side `trust: false` retains its tool confirmation behavior; ANVILYN policy still applies regardless. Source: [official Gemini CLI MCP documentation](https://geminicli.com/docs/tools/mcp-server/). An editable copy is in `examples/clients/gemini-cli.json`.

## OpenCode V1 (installed and tested)

OpenCode 1.18.27 uses the V1 `mcp.NAME` layout. Use `examples/clients/opencode-v1.json` for that major version. Its local MCP connection and ten-tool discovery were verified with network access denied; see [the observations](CLIENT_VALIDATION.md). The V1 and V2 schemas are distinct.

## OpenCode V2

The current V2 documentation nests named servers under `mcp.servers` and uses a command array:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "anvilyn": {
        "type": "local",
        "command": ["/absolute/path/to/anvilyn", "--config", "/absolute/project/anvilyn.toml", "mcp"]
      }
    }
  }
}
```

Merge into `opencode.json` or `opencode.jsonc` as supported by your installation. Older V1 examples use a different layout; use the documentation matching your major version. Source: [official OpenCode MCP documentation](https://opencode.ai/docs/mcp-servers/). An editable V2 copy is in `examples/clients/opencode-v2.json`.

## Other MCP clients

Configure a local STDIO command with the executable and the three arguments `--config`, the absolute configuration path, and `mcp`. Use the selected protocol revision's startup model: legacy initialization or current per-request `_meta` metadata. See `MCP.md` for both tested server flows. The server does not supply HTTP/SSE endpoints, provider authentication, browser login or remote discovery.

## Verify one client integration

1. Build/install ANVILYN and run `anvilyn --config ABSOLUTE_CONFIG doctor` locally.
2. Confirm the client launches the intended executable and configuration.
3. Connect and inspect the ten-tool ceiling; denied tools should be absent.
4. Invoke `project_inspect`, then try an unauthorized/traversal `project_tree` path and confirm a structured denial.
5. Check `audit_recent` for invocation metadata without arguments or project content.
6. Check the context resource and review prompt if the client exposes them.
7. End the client session and confirm the server process exits; inspect stderr for diagnostics.

Record the client version, OS, source revision, transport, negotiated protocol and actual observations in the release checklist. Do not mark a client verified merely because its example parses.
