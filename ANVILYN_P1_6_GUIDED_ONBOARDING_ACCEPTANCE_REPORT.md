# ANVILYN P1.6 guided onboarding acceptance report

Date:2026-12-03 (Asia/Manila).

## Decision

**Local engineering checks: PASS. Native execution: FAIL on initial source3be507a Windows tooling; Linux passed. Diagnostic-source rerun pending. Intended-client acceptance: PARTIAL / historical P1.5 only. Public-release readiness: FAIL / human decisions pending.** No native success is inferred from compilation or prior milestones. Authorized: unsigned source commits/push to main and native CI. No publishing, signing, tags, deployment or security-setting changes.

## Source identity

Started clean main fec83ef2d67156e20a3158b81f0c14f9d631c229. Existing files preserved; no reset/clean/stash/deletion or personal-settings edits. Local implementation/code/examples digest `1044245b1008849e8fef53a87594340b5a0f784562f7eeec9ca3711c5982fdcb`; release executable SHA256 `3bbc051cf23e25367ee49ca4285d009541488e8642bb6d2b89a122a87bcfa876`. Local checks ran on the dirty implementation snapshot; exact clean commit/tree/full inventory and source-bound hosted evidence will be recorded after the source push. The report/evidence documentation itself is outside this code digest. Source inventory hashes sorted path/type/mode/size/content records; ignored work/outputs excluded and links hashed without following.

## Implemented behavior

- `client preview CLIENT`: codex TOML and Claude Code/Cursor/Gemini/OpenCodeV1/V2 JSON native entries inside an explicit JSON envelope. Real selected configuration/policy required. Absolute current-executable/config arguments stay separate; strict path representations, client-specific interpolation rejection, safe operational errors. No Runtime/audit/client/provider/settings write or trust/approval grants. Copy the native entry, not the envelope. Future launch revalidates changed configuration/audit; preview is not a launch binding or client compatibility pass.
- `onboard`: actual Doctor diagnostics and capability decisions, actionable stable-ID next steps retaining selected configuration, actual lifecycle flag, min(20,max_results) audit suggestion. Warnings retain intentional empty grants. Missing/malformed config/policy/audit errors remain nonzero, safe and fail closed; no automatic repair. Doctor's version1 report gains additive capability_decisions (null until policy initialization), with previous behavior retained.
- Dependency-free project-understanding fixture: Node.js metadata, one source file, Git disabled, nine permitted tools. Real MCP initialization/exact discovery/read-only hints, inspection/context, traversal denial, sensitive-data omission, metadata audit and EOF are tested without a model/provider.
- Candidate guide/fixture hashes are required within the unchanged64-member archive bound. Downloaded-binary acceptance checks six preview schema objects/native snippets, unchanged project state, absolute executable/config and parent identity, actual immediate ordered startup/shutdown audit records and all ten known default grants, before later commands can create missing evidence.
- Current roadmap/onboarding/CLI/Doctor/security/client/architecture/workflow/install/maintainer docs are reconciled. No dependency, unsafe Rust, runtime ceiling, Windows ACL policy, workflow action/pin/permission or root license change.

## Local actual commands and counts

[Command records](docs/validation/2026-12-03/p1-6/local/local-checks.json), [additional commands](docs/validation/2026-12-03/p1-6/local/local-additional-checks.json), [security commands](docs/validation/2026-12-03/p1-6/local/local-security-commands.json).

macOS ARM64: cargo fmt --all -- --check; cargo check --workspace --locked; all-target/all-feature locked check; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --locked; cargo build --release --locked -p anvilyn-cli; Python tooling tests. All exited0. Rust140 passed/0ignored, tooling108/0skipped. Rust1.89 all-target compilation and140 workspace tests exited0; Actionlint0; LinuxGNU all-target compilation and WindowsMSVC strict Clippy0. Foreign-target checks are compilation, not native execution. Local native-harness calibration explicitly reports local_calibration/native_github_execution=false.

## Security matrix

| Case | Actual local outcome |
| --- | --- |
| Six client shapes and native TOML/JSON source roundtrip | PASS |
| Unicode/space/quote/backslash paths; selected config outside cwd | PASS; POSIX-only names/representation cases are platform-gated |
| Narrowed project, custom config, foreign cwd and executable next-step commands | PASS; decoy project is not inspected |
| Missing/malformed config, invalid policy, unknown selector and write authority request | FAIL CLOSED; safe code/exit1, no audit or config mutation |
| Preview with existing settings/audit history | PASS, unchanged bytes/no runtime |
| Non-UTF8/control paths and client interpolation in executable/config | FAIL CLOSED; native OS-string test avoids unsupported APFS filename creation |
| Empty grants | WARN/exit0, all gates denied, no suggestion to enable them |
| Corrupt audit | FAIL/exit1, original history preserved, no healthy next steps |
| Failed startup lifecycle flag | false; no claimed persisted records |
| Configured one-result audit budget | emitted command actually succeeds and returns one record |
| Real MCP fixture | exact nine names/read-only hints; invocation/context/denial/redaction/audit/EOF PASS |
| Native acceptance fake/missing/reversed/incomplete lifecycle and wrong grants | rejected; no reliance on later Doctor calls |
| Preview filesystem mutation and hardlinked config under different parent | rejected and evidence preserved |

## Failures, review and fixes

Original [RED/failure evidence](docs/validation/2026-12-03/p1-6/local/README.md) retained. Missing commands/fixture/native checks/payload tests failed before implementation. APFS rejected an invalid-byte test filename at fixture setup; native OsString argv proves rejection without unsupported file creation. An unconditional onboarding lifecycle flag was caught by a failing regression and corrected to actual stopped state. Strict Clippy caught a single-element test loop/collapsible if; code was corrected, no allow/ignore added.

Independent whole-change review found noP1 and fourP2: client settings interpolation despite JSON escaping, Windows canonical-vs-ordinary path spelling (including config-parent authority), an audit suggestion exceeding a valid result budget, and native evidence trusting self-reported lifecycle/grants. Each received failing regression then a correct fix, and the entire applicable suite passed. Additional coverage/documentation concerns were addressed: exact tool inventory, emitted commands in a narrowed root from foreign cwd, explicit unavailable native TOML parse on local Python3.9/3.10, clap usage-error/OS-I/O scope and fixture-local startup wording. No second reviewer pass or independent external assurance is claimed. No security test/finding/lint was weakened or suppressed.

## Clients and limits

No new installed-client/provider/model session was executed in P1.6. P1.5 clean-source named-client observations remain bound to c0388d9 and its actual versions/OS/scenarios: Codex backend functional cases passed with incomplete relay exit evidence in one session; Claude discovery/runtime audit passed with relay termination/invocation unverified; OpenCodeV1 discovery/shutdown passed, invocation untested. Cursor remains unavailable; its old docs URL redirected to a different product during schema review. Gemini0.72.0 remains blocked by default untrusted-workspace policy. OpenCodeV2, broader model/UI/reconnect/other-platform client flows remain untested. Preview and native server CI are separate from client interoperability. The P1.5 optional keytar deprecation remains unresolved; it is not a new production dependency.

Official schema/interpolation references: [Codex MCP](https://developers.openai.com/codex/mcp/), [Claude MCP](https://code.claude.com/docs/en/mcp), [Gemini configuration](https://geminicli.com/docs/reference/configuration/#settings-files), [OpenCodeV1](https://opencode.ai/v1/docs/mcp-servers/), [OpenCodeV2](https://opencode.ai/docs/mcp-servers/), [OpenCode interpolation](https://opencode.ai/docs/config/#variables). Runtime configuration/policy/storage/selector errors are sanitized; clap usage errors can echo argv, so secrets must never be supplied there. Absolute paths intentionally appear in successful owner previews/next steps. Local application requests do not imply a network sandbox or absence of OS I/O on mounted filesystems; client provider handling remains external.

Native Codex TOML is parsed when stdlib tomllib exists (Python3.11+ hosted runners). Local Python3.9/3.10 explicitly records unavailable native syntax checking rather than counting nonempty text as passed; source Rust roundtrip still executes. Application policy does not isolate same-user/admin processes, prevent all secrets in ordinary source, or make project content instruction-safe. No human onboarding/time target, complete data-loss prevention or universal compatibility is claimed.

## Security and release gates

Current local cargo-audit0.23.0 DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b` exited0:0advisories/warnings/ignores. Notices158 registry packages/96text blocks/0gaps, technical completeness/integrity true, legal approvalfalse. Production dependencies/lock and root MIT unchanged. GET-only readiness exits1 for disabled private reporting and absent effective branch controls; all seven human reviews unreviewed. No settings modified.

Remaining: human security/contact/branch/license/contribution/publisher/provenance/assurance/intended-client decisions; unavailable client/trust scopes and incomplete relay teardown evidence. Proposed P1.7: measured task-focused bounded context, source attribution/receipts and safe omission/truncation handling, while preserving current enforcement. Execution, dashboard, SDK stabilization and audit recovery remain separately staged proposals.

## Initial native failure — still unresolved

At source3be507ad040482b2f5a3a16748f76c493fba2de7, CI47061228490 and Security47061228539 passed; native47061229384 passed Linux and failed Windows inside the tooling suite, before hosted candidate acceptance. Windows Cargo/Rust/ACL checks passed; tooling ran108 with one failure and five explicit POSIX skips. test_available_host_runs_downloaded_artifact_without_native_claim reports “CLI help is incomplete” after --help exit0 in a release-binary calibration. The failure did not retain its actual help text. No root cause/fix is claimed yet. A test-first diagnostic change now preserves bounded static help stdout/hash in the failure evidence; acceptance is not weakened, and Windows must execute again. Original failed log/run/artifact evidence is retained.
