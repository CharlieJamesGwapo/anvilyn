# ANVILYN P1.6 guided onboarding acceptance report

Date:2026-12-03 (Asia/Manila).

## Decision

**Local and native engineering acceptance: PASS at `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`. Intended-client acceptance: PARTIAL / historical P1.5 only. Public-release readiness: FAIL / human decisions pending.** Native results below are actual execution of the exact clean source; foreign-target compilation remains separate. Authorized: unsigned source commits/push to main and native CI. No publishing, signing, tags, deployment or security-setting changes.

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

## Exact-source native acceptance — PASS

Accepted source `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`, Git tree `9db4c0508374c7277400e7d822bd2fd0044d76bd`, clean full source inventory aggregate `b496a54a216eb3db1484bd055ce8fefffdb240b3bf3f3c5325f3729b3ad9941c`, code/examples digest `fc31398d5997567d9ffcfc04d2cf4ed896fef823df5e3f4f4d422aca287b146f`. [Full source inventory](docs/validation/2026-12-03/p1-6/88662da/source-inventory.json) and [actual command/runner/artifact/security evidence](docs/validation/2026-12-03/p1-6/88662da/acceptance-summary.json) retain individual hashes/exits, not assumed equivalence with local work.

- [CI 47062892135](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47062892135): completed/success at `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`.
- [Security 47062891976](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47062891976): completed/success at `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`.
- [Native downloaded-artifact verification 47062892402](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47062892402): completed/success at `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`.

| Native host | Image / version / architecture | Rust passed / ignored | Tooling run / passed / skipped | Artifact ID | Archive SHA256 |
| --- | --- | --- | --- | --- | --- |
| linux | ubuntu26 / 20261122.9.1 / X64 | 139 / 0 | 109 / 109 / 0 | 15699195111 | `7cd130f35f27d208ef1271d90cbceac99f9c7b088e1554879540ed33bd2868c0` |
| windows | win25-vs2026 / 20261123.321.1 / X64 | 128 / 0 | 109 / 104 / 5 | 15699456196 | `8f7fa88d9164b01ac54adae166532e5342f82c50bb04b01f14f212d566ca4cfb` |

Native compiler 1.100.1 (20ddd0171 2026-11-25). Counts are per invocation, not sums across repeats. Windows helper13/storage3 passed, included/repeated rather than extra unique workspace tests. Five Windows POSIX-only tooling cases remain explicitly skipped; new P1.6 cases execute on their applicable platforms. No administrator/multi-account security or named-client execution is inferred.

- Native checks (macos-latest): 140 Rust/0 ignored; 109 tooling/0 skipped; every command exit0.
- Native checks (ubuntu-latest): 139 Rust/0 ignored; 109 tooling/0 skipped; every command exit0.
- Native checks (windows-latest): 128 Rust/0 ignored; 109 tooling/5 skipped; every command exit0.
- Rust 1.89 minimum (ubuntu-latest): 139 Rust/0 ignored; every command exit0.
- Rust 1.89 minimum (windows-latest): 128 Rust/0 ignored; every command exit0.

| Native host | Actual command | Exit |
| --- | --- | --- |
| linux | `/home/runner/.cargo/bin/cargo fmt --all -- --check` | 0 |
| linux | `/home/runner/.cargo/bin/cargo check --workspace --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo check --workspace --all-targets --all-features --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 |
| linux | `/home/runner/.cargo/bin/cargo test --workspace --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo build --release --locked -p anvilyn-cli` | 0 |
| linux | `/usr/bin/python -m unittest discover -s scripts/tests -v` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe fmt --all -- --check` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe check --workspace --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe check --workspace --all-targets --all-features --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe test --workspace --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe build --release --locked -p anvilyn-cli` | 0 |
| windows | `C:\hostedtoolcache\windows\Python\3.12.10\x64\python.exe -m unittest discover -s scripts/tests -v` | 0 |

Both downloaded extracted binaries passed archive/checksum/payload/source identity, executable startup/version/help, configuration/Unicode-space paths, lifecycle, MCP discovery/invocation/denial/confinement/audit/redaction/EOF and native audit permissions. New onboarding and six-schema preview checks verify unchanged synthetic project state, real current executable/config/parent identity, native TOML/JSON syntax, immediate successful ordered lifecycle audit records and actual ten default grants. Every guide/fixture/notice provenance payload hash matches committed bytes.

linux extracted binary SHA256 `bbf63167eded8a0b73a27c0b631ad5e804ab493dca0bb26ffc52a0bf49ab1ebd`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limitations `[]`.

windows extracted binary SHA256 `285edb77f275f7781dfd4fa5c8eb5b570422256d922a9a4e2d362c6bf4e8eaa2`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limitations `["Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired"]`.

Hosted strict audit cargo-audit 0.23.0, current DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`, exit0; no advisories/warnings/ignores. Notices158packages/96blocks/0gaps, completeness/integrity true, legal approvalfalse. PR-only dependency review is skipped on push; strict audit actually ran. GET-only maintainer snapshot exit1 remains: private reporting/branch controls absent and all seven human reviews unreviewed. Source gate exit0 grants no publication authority. No security settings changed.

Evidence-copy whitespace issue: the initial source commit retained extra terminal empty lines from raw command logs, which git show --check flagged. Versioned curation now normalizes only those terminal lines and retains raw/curated hashes in local/log-curation.json; original working outputs remain unchanged. No failure/result/content was removed or relabeled.

This report follow-up adds a repeated help-capture observational regression; runtime/CLI/packaging/workflow code remains unchanged. Its final source must pass native CI independently, rather than infer equivalence with the accepted109-test checkpoint. Final pushed main is verified separately in the delivered outputs report to avoid claiming unexecuted future commits. P1.6 engineering acceptance PASS; intended-client acceptance remains PARTIAL; public-release readiness remains FAIL pending human decisions.

## Final verification enhancement and open investigation

After accepted source88662da, added one real-binary tooling regression with32 paired pipe/file --help rounds (64invocations), comparing complete output and required command names while retaining bounded actual/reference output on failure. Local full tooling110 passed against the release binary. This adds observability/reproduction coverage; it is not a root-cause fix. The accepted109-test native checkpoint's Windows help output was complete (1531bytes, executable usage suffix .exe); Linux1527bytes, otherwise identical. The initial3be507a incomplete-help observation remains unexplained and an open release-quality investigation. No failed run is relabeled, no retry is hidden and no security assertion is relaxed. Final110-test source native results are recorded separately in the delivered report.
