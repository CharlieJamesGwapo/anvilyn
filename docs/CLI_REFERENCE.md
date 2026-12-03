# Current CLI reference

Use `anvilyn --help` and `anvilyn COMMAND --help` for the compiled argument tree. Owner flags `--config PATH`, `--json` and `--verbose` are global. Configuration defaults to `./anvilyn.toml` when present, otherwise strict read-only defaults at the current directory. A missing explicitly selected config is an error.

| Command | Actual behavior |
| --- | --- |
| `--version` | Print executable version without starting the runtime |
| `init` | Create owner-selected/default configuration; refuse overwrite |
| `config show` | Show validated configuration, including its root; owner command, not MCP output |
| `security inspect` | Enumerate known tools and actual configured capability decisions without runtime/audit initialization |
| `security explain OPERATION` | Explain that capability gate without executing it, granting it or validating resource access |
| `doctor` | Initialize runtime/policy/audit and report readiness; no remote-client/dependency audit probe |
| `status` | Report a newly initialized process's health; no daemon discovery |
| `inspect` / `context` | Invoke bounded read-only project inspection/context and audit outcomes |
| `audit --limit N` | Query metadata-only audit records; validated range1–200 |
| `skills list` / `validate` / `inspect NAME` | Inspect untrusted skill metadata; no script execution |
| `skills updates [--source PATH]` | Report installed drift/compare specifically selected local source, never apply update |
| `skills install SOURCE --allow-write` | Separate owner copy action; fixed MCP tools cannot invoke it |
| `skills install URL --git --revision FULL_SHA --allow-write --allow-network` | Separate owner pinned import with explicit flags; no automatic latest revision |
| `start` / `mcp` | Same STDIO runtime until EOF/termination; protocol stdout only, diagnostics stderr |

Results are pretty JSON by default, compact JSON with `--json`, except help/version and MCP protocol frames. There is no interactive approval prompt or quiet mode. Verbose diagnostics remain on stderr and omit request bodies/environment values. Security commands expose `schema_version=1`; other existing command shapes are not retroactively versioned by this increment.

An explanation's `authorization` contains `allowed`, stable `code` and fixed plain-English `explanation`. Codes are `allowed`, `unknown_capability`, `capability_not_granted`, `file_read_disabled` and `git_inspection_disabled`. Unknown input returns `operation=null` without echoing it. The shared evaluator drives actual authorization, but path/type/exclusion/audit/argument checks still run at invocation. Inspector output explicitly marks absent agent/approval/plugin systems; it does not invent their state.

Exit0 means the requested command/report completed; an explained denial still exits0. Exit1 is runtime/configuration/I/O failure. Invalid syntax/arguments use clap's exit2; help/version exit0. With `--json`, operation errors are JSON on stderr, without raw sensitive values. Broken audit storage still prevents actual runtime operations, even if policy inspection succeeds independently.

Try the [security tutorial](../examples/security-inspector/README.md) without a provider account. See [installation](INSTALLATION.md), [configuration](CONFIGURATION.md), [security limits](SECURITY.md) and [MCP](MCP.md). Proposed doctor flags, workflow commands, shell completions, generic `run` or plugin commands are not implemented and are intentionally absent from help.
