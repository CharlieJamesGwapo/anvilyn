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

## Structured Doctor continuation

The local Doctor implementation adds schema_version1, findings, summary, selected platform backend, git_candidate, runtime_lifecycle and explicit not_assessed scopes. Existing success fields stay available. PASS/WARN exits0; required FAIL exits1 with a structured stdout report plus the existing safe stderr error. It still initializes private audit storage; security inspect/explain remains the no-audit policy inspection route. See [DOCTOR.md](DOCTOR.md) for exact scope, side effects and compatibility.

## Bounded policy simulation (P1.2 local increment)

`anvilyn policy simulate workflow.json --json` evaluates a confined relative JSON capability-request file without runtime/audit/tool/MCP execution. `-` uses bounded stdin, including when file_read=false. A real valid --config or ./anvilyn.toml is required; no default grants are inferred. Exit0 means all simulated capability gates allowed; exit1 means denial or invalid config/input (report on stdout only for completed simulation); CLI usage errors remain2. Approval engine is not implemented, and approval-required count0 does not authorize unsupported operations. See [format, constraints and semantics](POLICY_SIMULATION.md) and the [tested example](../examples/policy-simulation/README.md).

## P1.3 native verification boundary

Doctor and policy simulate retain their schemas/exits. Actual Linux/Windows/Mac suites and downloaded Linux/Windows binaries passed atc38cb76; no command/grant/runtime/workflow change was needed. A parsed report is still not a grant, approval, connected client or proof of real invocation success. Exact source-scoped evidence and limitations: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

## P1.6 guided onboarding and previews

`anvilyn onboard [--json]` requires the explicit --config or existing ./anvilyn.toml and emits schema_version1/scope guided_local_project_readiness. It nests actual Doctor diagnostics, effective capability decisions and stable next-step IDs/argument arrays. WARN exits0; failure exits1 with a safe error on stderr; invalid CLI syntax exits2. It performs private audit startup/shutdown, never a project tool/client/provider call or repair. Empty grants remain restricted. A persisted lifecycle flag is true only after confirmed startup/shutdown; false may still leave a partial startup record.

`anvilyn client preview CLIENT [--json]` requires the same real configuration, validates Config/Policy without runtime startup, and emits preview_only=true, client_executed=false, format, configuration and native snippet. Select codex/claude-code/cursor/gemini-cli/opencode-v1/opencode-v2. Unknown selectors and unsafe path representations fail safely. No personal settings, client process, trust control, approval, audit state or explicit application network request is initiated. Copy only the native entry rather than the response envelope. Selected executable/configuration paths intentionally appear in successful owner output. See ONBOARDING.md for tutorial/schema/limitations.

Client settings interpolation is separate from JSON/TOML quoting. Preview rejects `${...}`-style openings in Claude paths, dollar-containing Gemini/Cursor paths (Cursor is conservative/unverified), and `{env:`/`{file:` openings in both OpenCode schemas, for executable and config paths. It does not read/expand environment variables or file references; choose a literal owner-controlled path. Ordinary dollar characters remain supported in Codex, Claude and OpenCode where those selectors do not interpret them. Client behavior remains version-scoped. See [Claude interpolation](https://code.claude.com/docs/en/mcp#environment-variable-expansion-in-mcp-json), [Gemini settings](https://geminicli.com/docs/reference/configuration/#settings-files) and [OpenCode variables](https://opencode.ai/docs/config/#variables).

Operational configuration/policy/storage/selector errors use safe messages without input values. Clap syntax/usage errors can echo supplied arguments; do not put secrets in argv. No explicit provider/network request is made by these commands, but owner-selected mounted/network filesystems and OS executable discovery may involve OS I/O; this is not a network sandbox.

## P1.7 task-focused context

`context plan --task TEXT [--max-files N] [--max-bytes N]` and `context verify PLAN_OR_DASH` require real configuration, both context/search capabilities and file reads. Plan emits schema_version1, attributed excerpts, fixed reasons, sanitized-source/excerpt/root hashes, stats and limits. Verify accepts the full report, from a confined relative path or bounded stdin, and emits index-only fresh/changed/unavailable entries. Nonempty all-fresh exits0; completed mismatch exits1 with structured stdout and no error stderr. Actual input/policy/audit failures exit1 with safe errors; usage errors remain2 and can echo argv. Mandatory audit is private and metadata-only. Neither command changes sources/config or invokes a model/client/MCP tool. Bare context is unchanged. See [CONTEXT_PLANNING.md](CONTEXT_PLANNING.md) for strict budgets, receipt semantics, hashing/privacy limits and storage guidance.

## P1.8 audit health and owner recovery

`anvilyn audit health --json` requires a real owner configuration and the configured audit_recent capability. It reads existing private storage, takes the existing bounded shared lock, scans the complete active file up to16MiB and validates every metadata record (known operation, exact schema, duplicates/types,4096-byte line cap and terminating newline). It creates no directory/file, performs no Runtime startup, appends no event and never repairs permissions. Missing/insecure/busy/over-limit checks cannot pass. This differs from bare audit --limit N, which retains its existing Runtime lifecycle/audit behavior.

Health schema_version1/scope owner_audit_health reports fixed status/code/severity/remediation, byte count, SHA256, valid/invalid record counts, remaining bytes and explicit unassessed scopes. No record body, unknown operation, path or private value is echoed. Healthy and near_capacity exit0; missing, busy, insecure_or_unavailable, inspection_limit, invalid_request, invalid_records or capacity_reached exit1 with the report on stdout and no synthesized invalid-input stderr. Real config/policy errors use safe stderr/exit1; usage errors remain2 and may echo argv. Never put secrets in argv. A schema-valid file is not authenticated history, and remaining bytes do not guarantee a successful future write. Near-capacity warns at90%; capacity_reached means exactly16MiB. Larger files require owner forensic handling and cannot be recovered by this bounded command.

### Preserve before starting fresh

Stop or pause agent sessions before recovery so in-flight operation events do not span snapshots and the new active log. Retained runtime append handles remain valid, but recovery is not an atomic boundary around a whole tool invocation.

1. Run audit health and review the findings and exact sha256. Keep evidence private; raw audit hashes can correlate known data and are not anonymity or signatures.
2. Choose an unused archive label (1..32 lowercase ASCII letters/digits/hyphens). Review the action before adding --allow-write:

```sh
anvilyn --config /absolute/project/anvilyn.toml audit recover --archive owner-2026-12-03 --expect-sha256 HASH_FROM_HEALTH --allow-write --json
```

3. The command opens existing objects only, obtains the same one-second exclusive audit lock, and requires the current bytes to match that exact digest. It creates private recovery-LABEL.jsonl containing every original byte, including corrupt/invalid UTF8 data; flushes and rereads it; creates/flushed recovery-LABEL.receipt.json with verified snapshot/reset intent; revalidates security, unchanged original, snapshot and receipt immediately before resetting the active file in place. It then writes/syncs one metadata-only audit_recover success record. No source/configuration file is changed.
4. Require a successful command and active_reset_recorded=true, then run audit health, audit health --archive LABEL and ordinary Doctor/MCP checks. Archive health returns preserved_snapshot only when its raw hash/size match the private intent, even when invalid_records>0. That status verifies preservation, not valid historical records or reset completion. Active health must be assessed separately.

No consent, stale hash, unsafe names, security failure, collision or preparation failure may reset the active log. Existing snapshot/receipt names are never overwritten. Partial/new files remain as evidence on failure; there is no automatic rollback, deletion, retention purge, grant, contention retry or ACL repair. An error during/after reset can leave active empty/partial even though the original snapshot and intent were prepared; do not assume an error means nothing changed. Inspect health and retain every file before choosing a new reviewed action. The intent receipt always says completion_not_attested; only the successful recovery response attests the performed reset. It is not a signature.

File flushes are required. POSIX also requests directory sync; Windows directory-entry/power-loss/remote-filesystem durability is not attested. This is not a universal crash-proof backup mechanism; keep independently reviewed backups for such requirements. Same-user/admin/SYSTEM and non-cooperating processes remain outside application isolation. Private snapshots can contain sensitive corrupt data and require the same protection as the original; no raw export/view command or MCP archive/recovery tool is added.

Windows normal runtime handles retain append-only access. Health gets read-only handles; only explicit owner recovery gets overwrite access to the existing active object. All retain protected owner-only DACL/no-delete-sharing/reparse/hardlink/effective-identity checks. Unix maintenance uses retained nofollow root/directory/file handles and private mode/link/object binding checks. Neither platform silently repairs an insecure store. See WINDOWS_AUDIT_SECURITY.md and SECURITY.md for existing limits.

The new audit_recover operation uses the existing four-field metadata schema. Older ANVILYN binaries may reject it and fail closed; use the corresponding source-version binary. No MCP tool/capability ceiling or client settings/provider behavior changes. Actual source-bound execution belongs to ANVILYN_P1_8_AUDIT_RESILIENCE_ACCEPTANCE_REPORT.md; named-client qualifications remain historical and partial.

Strict P1.8 decoding requires named JSON objects, string outcomes and duplicate-rejecting typed fields; positional record/intent arrays and object-valued outcomes are refused. Ordinary invocation auditing maps the reserved audit_recover name to unknown, so an untrusted MCP tool name cannot impersonate an owner recovery event. Labels/digests are validated before selecting write-capable access. Leading-hyphen value tokens reach the safe validator; unrelated usage errors can still echo argv. Linux directory sync reopens a read-capable descriptor relative to the retained directory and verifies identity because traversal descriptors use O_PATH and cannot be fsynced. Native success of that corrected path remains required.

## P1.9 offline selected audit evidence

```sh
anvilyn --config /absolute/project/anvilyn.toml audit verify --active --json
anvilyn --config /absolute/project/anvilyn.toml audit verify --archive owner-recovery-1 --json
anvilyn --config /absolute/project/anvilyn.toml audit verify --active --archive first --archive second --json
```

Explicitly select 1–16 unique sources: active history with `--active`, recovery snapshots with repeated `--archive LABEL`. No source or archive discovery is implicit. Active is summarized first, then snapshots in argument order. Labels are the P1.8 lowercase ASCII/digit/hyphen labels (1–32 bytes), not paths. Even archive-only selection requires an existing private active file as the lock/security anchor. This is verification inside the configured private store, not an importer for arbitrary copied files. Real configuration and the `audit_recent` grant are required; read-only owner verification needs no write consent and cannot grant permissions.

All selected files are read through retained private handles under one existing one-second shared active lock, with a 16 MiB per-source and 32 MiB total selected-history bound (plus at most4096bytes per selected intent receipt). Missing/insecure/uninspectable/over-budget evidence is a refusal with no partial success. The verifier checks selected snapshot raw bytes against strict local intent receipts, and scans all selected history for the same metadata schema as health: named objects, unique known fields, unsigned integers, known operation/string outcome, at most4096bytes per LF-terminated record. Empty logs are structurally valid. Capacity does not make a schema-valid file invalid: use `audit health` separately for capacity/write readiness.

Schema1 output scope `owner_audit_verification` contains fixed status/code/remediation, `verified`, requested source count, ordinal source summaries (`kind`, bytes, valid/invalid counts, snapshot integrity), aggregate schema/snapshot findings, bounds, `mutation_performed=false` and `not_assessed`. It omits labels, paths, roots, hashes, record bodies, operation names and timestamps. Counts/sizes/kinds still disclose metadata; keep reports private when those are sensitive. Ordinals map to the supplied selection order. No raw content is printed even for corrupt/non-UTF8 history.

A corrupt raw snapshot can have `snapshot_integrity=true` while `all_selected_schema_valid=false`, status `invalid_records`, exit1. It faithfully preserves invalid history, not valid audit records. `verified` exits0 only when the whole selected set was read, all selected snapshots matched their receipts and all selected records matched the schema. `invalid_request`, `missing`, `busy`, `inspection_limit`, `insecure_or_unavailable` and `invalid_records` exit1 with the structured report on stdout and no extra synthesized error on stderr. Failures that prevent inspection of the whole selected set withhold partial source summaries and leave aggregate checks null; completed `invalid_records` findings retain summaries and set the schema aggregate false. Actual config/policy failures use existing safe stderr/exit1; CLI usage failures exit2 and can echo argv, so never place secrets in arguments.

Verification does not initialize a runtime, invoke MCP, contact a client/provider/network, append/reset/repair, change permissions or delete evidence. It checks only selections, not unselected files. Use it while sessions are paused for easier interpretation; the lock serializes cooperating store operations, not complete invocations or malicious same-user/admin writes. Local checksums and valid schemas do not attest authenticity, completeness, cross-source chronology, de-duplication, reset completion, crash/power-loss durability or future write success. There is no merged history, new chain/signature, release approval or new MCP tool. Existing `audit`, health and explicit owner recovery behavior remains.

P1.9 read-only/no-mutation means no application write/create/append/reset/repair/permission change. Unchanged byte/entry checks do not attest access-time or other host bookkeeping invariance. The32MiB selection limit counts raw history; each selected intent is separately bounded to4096bytes.
