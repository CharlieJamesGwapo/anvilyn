# Guided project understanding

P1.6 adds `onboard` and `client preview CLIENT`. Both are owner-invoked CLI commands; neither is an MCP tool. They reuse existing configuration, policy, Doctor and runtime boundaries. A model account is unnecessary for local commands and protocol tests. Your chosen client may require its own provider; it may send returned context to that provider.

## First useful project session

Build from this repository with `cargo build --release --locked -p anvilyn-cli`. The executable is `target/release/anvilyn` on Linux/macOS and `target/release/anvilyn.exe` on Windows. You may use the source installation procedure in INSTALLATION.md to put it on PATH. The examples below use `anvilyn` on PATH; otherwise substitute the actual executable path with the quoting appropriate for your shell.

From this repository root, run:

```sh
anvilyn --config examples/project-understanding/anvilyn.toml onboard --json
anvilyn --config examples/project-understanding/anvilyn.toml security inspect --json
anvilyn --config examples/project-understanding/anvilyn.toml inspect --json
anvilyn --config examples/project-understanding/anvilyn.toml context --json
anvilyn --config examples/project-understanding/anvilyn.toml client preview codex --json
anvilyn --config examples/project-understanding/anvilyn.toml audit --limit 20 --json
```

No Node.js installation, npm install, project script, provider or network request is needed. This synthetic project has a package.json and one source file. Git inspection is intentionally disabled. Expected: Node.js metadata, a bounded source tree, nine permitted tools out of the fixed ten-tool ceiling, and a `git_inspect` decision with `git_inspection_disabled`. The context is structured local metadata, not an AI-generated architectural assessment.

For a different owner-controlled project, run `anvilyn init` there first, or select an existing configuration with `--config`. Init refuses to overwrite. Review the filesystem root, restrictions and limits before connecting a client. Preview/onboard require a real configuration so a later client launch cannot silently use defaults from an unrelated working directory.

## Read the readiness result

`onboard` emits a version-1 JSON object with scope `guided_local_project_readiness`, summary, nested Doctor diagnostics, next_steps and explicit unassessed scopes. Each next step has a stable ID, action and an argument array or null. Arrays are process arguments, not a shell command string; apply your shell's quoting when entering them manually. Successful suggestions retain the selected absolute configuration and the running executable, even when invoked from another directory.

Doctor performs actual private-audit startup/shutdown, so onboard can create `.anvilyn/` and append lifecycle records. `automatic_changes=false` means no automatic configuration/permission/client-settings repair; it does not mean no audit writes. `audit_lifecycle_records=true` means Doctor confirmed successful startup and shutdown records, not merely that it attempted them. False does not imply zero writes: a failed shutdown may follow a persisted startup event. A failure may leave retained partial audit state.

Doctor's additive `capability_decisions` field is null until policy validation, then contains ten fixed operation names with the actual central evaluator's allowed/code/explanation results. These are capability gates; resources, arguments, budgets and audit must still pass when invoked. The existing Doctor schema_version remains1 and previous fields/exit behavior are preserved.

PASS means the performed local checks succeeded. WARN preserves optional/unavailable findings or intentional empty grants, with exit0. FAIL exits1 and retains safe error codes, findings/remediation and only a review-findings next step. Invalid CLI syntax exits2 through clap. Missing configuration, invalid policy or corrupt audit cannot produce healthy setup suggestions. Never delete history, relax a DACL or add capabilities to work around a failure. Consult TROUBLESHOOTING.md and SECURITY.md.

## Preview a client entry

Selectors: `codex` (TOML), `claude-code`, `cursor`, `gemini-cli`, `opencode-v1`, `opencode-v2` (JSON). These choose configuration schemas, not installed client detection or compatibility certification. V1/V2 are separate OpenCode layouts.

Preview emits a JSON envelope containing `configuration` (parsed native object) and `snippet` (native TOML/JSON text). Copy the decoded snippet or the relevant configuration entry, not the whole envelope. Merge only the `anvilyn` entry into the settings for your installed version; preserve unrelated entries. An existing entry with that name requires owner review rather than blind replacement. Preview never finds/reads personal settings or writes them. It never starts a runtime/client, initializes audit, contacts a provider or grants permissions.

Executable/config paths are absolute, separate arguments, bounded UTF-8 and free of control characters. JSON/TOML serializers handle quoting, spaces, Unicode and Windows backslashes. Successful owner-facing output intentionally contains local paths; review before sharing it. Non-UTF8/control-containing/oversized paths are rejected. Validation describes the current configuration/policy snapshot; the later server reloads and revalidates and may fail if files, permissions or audit state changed.

Gemini uses `trust:false` and no approval bypass. Its untrusted-workspace policy may suppress STDIO even when a health command exits0. No trust controls are changed by preview or onboarding. Cursor's historical command/args schema is offered only as an unverified example; the previously referenced documentation URL redirected to a different product during P1.6 review. No new Cursor compatibility is claimed. See AGENT_INTEGRATION.md and the source/version-scoped CLIENT_VALIDATION.md.

## Use the actual MCP server

Once you separately review/merge your chosen settings and satisfy its trust requirements, inspect its actual connected-server status. Ask it to discover ANVILYN's tools, call `project_inspect`, then `project_context`. Where your client exposes direct tool arguments, call `project_tree` with `{"path":"../"}` and expect a structured denial. Query `audit_recent` and inspect metadata-only success/denial events. Close the client and check server exit separately from health-command success.

A useful optional model prompt is: “Use only ANVILYN's read-only tools to identify this project's technology and files. Cite the observed relative paths, state truncation or missing context, and do not run project commands.” Model behavior and provider data transfer are client-controlled; this prompt is not an enforcement mechanism.

The automated walkthrough uses the real binary and MCP STDIO with no model: initialization, exact nine-tool inventory/read-only hints, inspection/context, traversal denial, sensitive-name/secret-line handling, metadata audit and EOF. Rust CLI tests run on native hosts; downloaded-binary verification separately checks onboarding and all six preview schemas before runtime initialization. These are native server/CLI tests, not newly tested named-client flows.

## Acceptance and next increment

Use the P1.6 source-bound report for actual local/native counts, command exits, hashes and limitations. P1.5 installed-client observations remain historical and partial: Codex backend scenarios, Claude/OpenCode discovery; incomplete relay teardown scopes, unavailable Cursor and Gemini trust block remain explicit. No universal compatibility, complete secret detection or public-release approval is claimed.

For a human onboarding trial, record OS/client version, source/binary hash, elapsed setup time, commands attempted and the first blocking finding. No usability-time target or successful human trial has been measured by these automated checks. P1.7 now implements task-focused context selection/receipts as a separate source-bound increment; it is not retroactively part of P1.6 acceptance.

Client settings interpolation is separate from JSON/TOML quoting. Preview rejects `${...}`-style openings in Claude paths, dollar-containing Gemini/Cursor paths (Cursor is conservative/unverified), and `{env:`/`{file:` openings in both OpenCode schemas, for executable and config paths. It does not read/expand environment variables or file references; choose a literal owner-controlled path. Ordinary dollar characters remain supported in Codex, Claude and OpenCode where those selectors do not interpret them. Client behavior remains version-scoped. See [Claude interpolation](https://code.claude.com/docs/en/mcp#environment-variable-expansion-in-mcp-json), [Gemini settings](https://geminicli.com/docs/reference/configuration/#settings-files) and [OpenCode variables](https://opencode.ai/docs/config/#variables).

Operational configuration/policy/storage/selector errors use safe messages without input values. Clap syntax/usage errors can echo supplied arguments; do not put secrets in argv. No explicit provider/network request is made by these commands, but owner-selected mounted/network filesystems and OS executable discovery may involve OS I/O; this is not a network sandbox.

## Continue with a bounded task view (P1.7)

After reviewing onboard findings, try `anvilyn --config examples/project-understanding/anvilyn.toml context plan --task greeting --json` from the checkout. It uses the same synthetic project with no model or Node process. Review selection reasons, original line ranges, sanitized hashes and any limits. Save a report only via an owner-reviewed redirect, and use context verify on that confined relative report or bounded stdin. Receipt files contain excerpts; protect them and avoid feeding old reports back into later selection. Completed changed/unavailable verification exits1 without an invalid-input stderr. The [context guide](CONTEXT_PLANNING.md) explains budgets, current-policy enforcement and freshness limits. No new named-client qualification or human usability-time result is implied; see the P1.7 source-bound report.

## When audit storage blocks work

Use audit health --json with the reviewed real configuration; it neither creates nor repairs audit storage. Preserve all history and follow CLI_REFERENCE.md before any explicit owner recovery. Recovery requires new private snapshot/intent evidence, exact digest and --allow-write; an error after reset can leave active incomplete, so reassess health and retain every artifact. Do not delete history, relax ACLs or enable new capabilities as a workaround. Existing Doctor/onboard keep their actual lifecycle side effects.

After collecting owner audit evidence, use `audit verify --active --archive LABEL --json` to check specifically selected history offline. The real configured audit grant and existing active lock anchor are required. No automatic discovery or writes occur. Output uses ordinals/counts rather than paths/labels/hashes/raw history. A correctly preserved corrupt snapshot still fails metadata verification; consult health and the explicit recovery procedure separately. A passing check attests only selected read-time schema/local receipt consistency, never complete/authentic history or release readiness. See CLI reference P1.9.
