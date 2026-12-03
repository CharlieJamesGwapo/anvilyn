# Threat model and security boundaries

ANVILYN limits what an MCP-connected agent can request through this runtime. It assumes the owner deliberately selects the binary, client launch command and project configuration. Project files and installed skill instructions remain untrusted data.

## Enforced application controls

- The fixed ceiling contains ten read-only MCP tools. Unknown capabilities are denied. Configuration can narrow the allowlist, disable file reads or disable Git inspection; it cannot add capabilities.
- Configuration rejects unknown fields, malformed TOML, unsupported types, mutation/network flags and disabled approval requirements. Its project root must stay inside the configuration directory. A configuration file is not permission to escape that authority.
- Project content is opened relative to an approved directory handle. Portable relative paths, sensitive-name exclusions, no-follow directory/file opens and regular-file checks prevent ordinary traversal and symbolic-link escapes. Symbolic links inside the root are also denied.
- Exclusions are case-insensitive. Hard exclusions include `.env*`, private credential/config directories, key/certificate/database suffixes, `.git`, `.anvilyn`, dependency/build directories and nonportable device names. Owner exclusions add restrictions; they cannot remove hard exclusions.
- File size, traversal depth/entries, query size and result counts are bounded. Search is literal and never executes a pattern or command. Manifest inspection returns selected metadata, not raw manifest bodies.
- No tool exposes environment-variable values as project content. Selected OS launch variables may be used internally when starting Git. Diagnostics and structured client errors omit raw project content, argument values and underlying sensitive paths.
- Skills are parsed and copied as data. `allowed-tools` metadata grants no permission. Risky instruction patterns produce warnings, not a claim that other content is safe. There is no automatic script execution.
- CLI `skills updates --source PATH` reads a specifically owner-selected source as data, compares hashes against a validated receipt and never installs an update or runs scripts. It is not exposed through MCP and never queries remote sources.
- CLI installation is a separate owner action requiring `--allow-write`; pinned HTTPS Git import also requires `--allow-network`. These flags are never available to MCP callers and do not change the running read-only policy.

## Git boundary

Project reads cannot browse `.git`. `git_inspect` is a separate explicitly authorized operation that inspects policy-visible status through a fixed Git subprocess. Helper-capable local Git configuration is rejected; environment, fsmonitor, hooks, submodule processing, pager and diff-helper behavior are restricted. Git output is capped at 64 KiB and command time at three seconds.

Linked worktrees, metadata symlinks, config includes, custom filter sections and alternate object directories are unsupported. Git metadata enumeration also has entry/depth preflight limits; a repository can be rejected before status when its metadata exceeds those budgets. The runtime pins Git/worktree paths so a project `core.worktree` setting cannot redirect status. A missing Git executable or rejected repository returns a safe error rather than raw Git stderr. Git is resolved to an absolute executable from absolute owner PATH entries, excluding the project and any untrusted source/cache roots relevant to the operation. Relative PATH entries, project-local executable targets and Windows command-script extensions are not accepted. The selected external Git executable and its installation remain part of the owner's trusted computing base.

## Audit writes and redaction

The runtime writes `.anvilyn/audit.jsonl` even when project capabilities are read-only. On Unix, the directory must be private (`0700`) and the file private (`0600`); symbolic audit paths are rejected, and hard-linked audit files are rejected on Unix. The local Milestone 8C Windows implementation creates protected current-user-only DACLs atomically, rejects insecure existing stores without repair, and validates retained object handles before reads/appends. Current protected-DACL behavior passed native Windows acceptance on the revision in the 8C report; historical inherited-ACL results remain separate. See [Windows audit security](WINDOWS_AUDIT_SECURITY.md) for the exact policy, migration requirements and limitations.

Audit accepts a fixed schema: timestamp, known operation name, outcome and elapsed milliseconds. Raw arguments, search queries, file/skill contents, environment values, Git URLs and arbitrary error text are not accepted. Unknown operation strings become `unknown`. This avoids storing secrets by construction rather than by attempting to recognize every secret afterward.

The append-only log uses OS file locks, bounded records and durable writes. Contended OS lock acquisition has a one-second deadline and fails closed instead of waiting indefinitely. Capacity is 16 MiB; it does not rotate or silently discard old records. Storage failure/capacity exhaustion fails operations closed. Stop the runtime and arrange an owner-approved archival/recovery procedure before reuse. Do not remove audit history as an automatic cleanup step.

The final audit record is checked before append and storage is validated when reopened. A truncated or malformed final record refuses further appends and runtime restart rather than merging new data into the damaged tail. This is tail validation, not a claim that every historical record is revalidated on each write.

A start record without a terminal result can indicate interrupted execution. The log is not signed, tamper-evident or a separate trust domain: an account that can modify it can alter history. Corrupt records fail queries rather than being echoed as arbitrary fields.

## Limits and owner responsibilities

This is not a complete filesystem sandbox, malware sandbox or multi-user security boundary. The process still has the launching account's OS permissions. Other code in the same process, a compromised binary/Git executable, and another same-user process are outside MCP policy enforcement. Use OS sandboxing or a dedicated account/container when that stronger boundary is required.

Hard links do not provide independent content isolation: an allowed regular file may alias data whose name is outside the project. Sensitive data copied into otherwise permitted source files can also be returned. Name exclusions and heuristic sensitive-line omission do not constitute complete secret detection or data loss prevention.

Keep the project, configuration and launch command owner-controlled. Shared writable roots and malicious same-user filesystem races require OS-level controls, particularly around subprocess-based Git metadata. Configuration cannot defend against an attacker who can replace the binary or modify the owner's configuration before launch.

The client decides whether to send returned context to its model provider. ANVILYN itself sends no project content to an AI service; choosing a remote-model client changes the overall data flow. Prompt-injection defenses in this runtime label content as untrusted but cannot control how another agent follows instructions.

## Release security checks

Run the policy, context, skills, audit, runtime and STDIO tests on each supported native platform. Review the crate lockfile, Git helper defenses, import receipts and artifact hashes before release. Independent review, actual native CI results and a real private vulnerability-reporting channel remain release gates. See `RELEASE_CHECKLIST.md` and the root `SECURITY.md`.

## Capability explanations

Owner `security inspect`/`security explain` reports derive from the same evaluator as real authorization. They are read-only policy diagnostics, not an approval or a claim that a resource can be accessed. No arbitrary unknown operation, root path, secret or caller value is included in explanation text. These commands deliberately do not initialize audit storage, so their success says nothing about audit readiness; actual invocations still fail closed on storage errors. Configuration/policy construction remains validated and can fail.

## Doctor diagnostic boundary

Doctor now emits fixed-text PASS/WARN/FAIL findings, including configuration, policy and audit failures, without exposing paths, configuration bodies, environment values or SDK diagnostics. It performs no external program execution or explicit network request; owner-selected filesystem/PATH locations may involve network mounts. Git discovery uses the existing root-excluding trusted-path resolver and reports presence only. Named-client connectivity, advisory health, provider integrations and tool execution are explicitly not assessed.

Audit initialization/shutdown side effects remain intentional and documented. Corrupt/insecure stores are refused unchanged; capacity exhaustion at shutdown produces FAIL/ready=false and preserves existing history plus any successful startup record. A diagnostic command never grants missing capabilities or repairs permissions. Current local tests do not substitute for new native Linux/Windows acceptance.

## P1.2 bounded simulation boundary

Owner CLI `policy simulate` accepts a strict bounded capability list, not an executable workflow. Policy::simulate reuses the actual capability evaluator and performs no I/O; CLI only reads validated config/root/request input, then prints safe fixed-text results. It does not create Runtime, invoke tools/MCP/Git, issue network requests, create audit state, change files or grant permissions. Arbitrary unknown names and config/project/path/environment values are excluded from reports. Simulated allow is not resource validation or a later execution grant. There is no approval engine: unsupported actions remain denied, no simulated human approval exists. A Mac test runs under OS-denied network/writes/other-program execution; this harness does not add a product sandbox. Owner-selected mounted/network filesystems can still cause OS network traffic during reads. See [full limits](POLICY_SIMULATION.md) and [troubleshooting](TROUBLESHOOTING.md).

## P1.3 native audit and open public-release gates

Implementationc38cb76 passed native Linux/Windows workspace/Doctor/simulation/CLI, Windows helper13/storage3, downloaded binaries/MCP/confinement/audit/privacy and strict advisory checks. Hosted macOS/no-effect tests also passed. No implementation/workflow failure required a fix; controls were preserved. This is engineering evidence, not independent assurance or legal approval. Unsupported hosts and genuine approval transitions remain outside implemented scope. At that P1.3 checkpoint, disabled private reporting, absent observed branch controls, two notice gaps and human decisions remained release gates; P1.4 resolves the technical notice gaps below. No settings changed. See ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

## P1.4 distribution notice integrity

The shared notice gate rejects missing and corrupt referenced text and preserves raw CRLF bytes. This is technical inventory integrity, not legal approval or publisher authentication. The two winapi GNU0.4.0 supplements use pinned source-equivalent upstream files; no unique publishing checkout is asserted. No runtime policy, Windows ACL enforcement, STDIO handling or dependency changed. Maintainer reporting/branch controls and accountable human/legal/publisher decisions remain separate release blockers; see MAINTAINER_DECISIONS.md.

## P1.5 verification instrumentation

The optional source-checkout client_protocol relay retains bounded allowlisted protocol metadata only and fails observation on malformed/incomplete sessions; it is not a runtime capability or an OS sandbox. Actual named-client probes use synthetic roots, a credential-free child environment and calibrated macOS network/personal read/write denial. Evidence-log handling is distinct from the audit store protected-DACL policy. Human reporting/branch/legal/publisher gates remain unresolved; no settings change or external report is made. See CLIENT_TESTING.md and MAINTAINER_HANDOFF.md.

## Guided onboarding and client previews

Preview is owner-facing configuration output, with intentional absolute executable/config paths. It validates the current real Config/Policy snapshot, has no runtime/audit startup or personal settings access, and never grants authority or changes trust. Serializers retain arguments separately; non-UTF8/control-containing/oversized paths fail safely. Future client startup reloads/revalidates configuration and audit. Onboard intentionally performs Doctor lifecycle/audit writes and reports failed/unavailable checks honestly; no repair, project tool invocation or permission change occurs. Neither command controls the client's provider/network behavior or establishes end-to-end local data handling. The fixed runtime ceiling and platform audit enforcement remain unchanged. See ONBOARDING.md.

Client settings interpolation is separate from JSON/TOML quoting. Preview rejects `${...}`-style openings in Claude paths, dollar-containing Gemini/Cursor paths (Cursor is conservative/unverified), and `{env:`/`{file:` openings in both OpenCode schemas, for executable and config paths. It does not read/expand environment variables or file references; choose a literal owner-controlled path. Ordinary dollar characters remain supported in Codex, Claude and OpenCode where those selectors do not interpret them. Client behavior remains version-scoped. See [Claude interpolation](https://code.claude.com/docs/en/mcp#environment-variable-expansion-in-mcp-json), [Gemini settings](https://geminicli.com/docs/reference/configuration/#settings-files) and [OpenCode variables](https://opencode.ai/docs/config/#variables).

Operational configuration/policy/storage/selector errors use safe messages without input values. Clap syntax/usage errors can echo supplied arguments; do not put secrets in argv. No explicit provider/network request is made by these commands, but owner-selected mounted/network filesystems and OS executable discovery may involve OS I/O; this is not a network sandbox.

## Task-context receipt boundary (P1.7)

Owner plan/verify requires real configuration, context/search/read grants and successful private audit. Receipt JSON is untrusted and bounded64KiB with strict fields/duplicates/types/ranges/hashes/counters. Verification rechecks current root binding, grants, exclusions and traversal/read limits, returning fixed index-only statuses without reflecting untrusted paths/text/hash values. It never treats a receipt as permission or silently repairs missing/changed sources. Failed/partial I/O is charged to global budgets before errors propagate.

Source hashes identify sanitized line views: hidden values are null placeholders and controls/line endings normalize. A secret-only change can remain fresh. Root hashes are scope bindings, not anonymity, signatures or trusted origin. Heuristic redaction does not catch all secrets; excerpts and filenames require owner review before provider sharing. Reads are confined but not an atomic snapshot or hard-link/same-user isolation. CLI task arguments can appear in OS process listings or usage errors; never pass secrets. Mandatory metadata-only project_context audit success means evaluation completed, not that a receipt is fresh. See CONTEXT_PLANNING.md. No security setting, grant, client trust, model request or MCP capability is added.

## Owner audit recovery boundary

P1.8 audit health inspects existing private audit storage without Runtime initialization or mutation, requires real configuration/audit_recent access, and reports bounded full schema validity rather than authenticated or complete history. Explicit recovery additionally requires --allow-write, exact current raw digest and a new safe archive label. It snapshots/flushed/verifies all original bytes and private intent before active reset under the current bounded lock. All old history stays in private evidence, including malformed data; no deletion, automatic repair, permission change or MCP recovery is introduced. Failure after reset can leave active empty/partial; success is never fabricated and prepared evidence is retained. Archive-health checksum preservation is distinct from valid records/reset completion. Raw hashes can correlate data, and snapshots can contain sensitive material; no body is echoed. Stop sessions to avoid operation events spanning the archival boundary. Same-user/admin/non-cooperating processes and universal power-loss durability remain outside guarantees; use independent backups where required. Exact procedure/limits: CLI_REFERENCE.md.

### P1.9 selected evidence boundary

`audit verify` is an owner-only offline, existing-store read path gated by real configuration/`audit_recent`. Explicit active/recovery selections (1–16, unique, strict labels) use one bounded shared lock and existing retained-handle private security checks. Bound16MiB/source,32MiB total. Archive receipts establish local raw checksum/size consistency; strict metadata validity is independent and corrupt preserved snapshots cause verification exit1. No discovery, arbitrary-path import, auto-repair, append, reset, cleanup, permission grant or MCP tool.

Reports omit source identifiers, digests, record fields and parse/I/O details. Ordinals/counts/sizes/kinds remain potentially sensitive metadata. Invalid selection/inspection failures return fixed findings and no partial success; config/grant failures retain safe errors. CLI usage diagnostics may echo argv. Existing active file is required even for archive-only selection. All unchanged Windows protected-DACL and Unix mode/type/link/confinement checks apply to active files, selected snapshots and receipts. Cooperative locking is not isolation from same-user/admin/non-cooperating mutation or an authenticated atomic snapshot. Checks do not establish complete/tamper-evident history, cross-source ordering, reset completion, power-loss safety or future write readiness. No security setting or human approval follows from a successful check.

P1.9 read-only/no-mutation means no application write/create/append/reset/repair/permission change. Unchanged byte/entry checks do not attest access-time or other host bookkeeping invariance. The32MiB selection limit counts raw history; each selected intent is separately bounded to4096bytes.
