# ANVILYN P1.9 offline selected audit evidence acceptance

Date: 2026-12-03 (Asia/Manila).

## Decision and source

Local and native engineering acceptance: PASS at `fa5a8c66dfec6c6177567a30a52b8a672b873511`, never inferred from P1.8. Intended-client qualification remains PARTIAL/historical P1.5; public-release readiness remains FAIL/human gates pending. Baseline clean main `a80255f7ad0cfb82fca5b77f5d15a02cbfa1ea96`. Accepted clean SHA, inventories, runner identities and commands are recorded below, never inferred from historical P1.8 results. User authorizes unsigned main commits/push/native CI, prohibits publishing/signing/tags/deploy/security-setting changes. Existing history/work preserved without reset/clean/stash/deletion.

## Functionality and architecture

`audit verify --active --archive LABEL ... --json` explicitly selects 1–16 unique active/recovery sources inside the real configured private store. No default selection/discovery. Active precedes labels in argument order. Strict existing labels:1–32lowercase ASCII/digit/hyphen bytes. Existing active file is required as read-lock/security anchor even archive-only; no arbitrary exported-file import. Real Config/Policy/audit_recent grant before store access. No runtime bootstrap, MCP/client/provider invocation, network, creation, append, reset, repair, cleanup or permission change.

Storage reuses retained read-only private handles, exact existing Windows owner/protected-current-user DACL/type/reparse/link checks, Unix nofollow/mode/link/object binding and existing one-second shared active lock. Whole selected set is read under one lock. Maximum16MiB/source and32MiB selected history total (each intent separately bounded to4096bytes), with remaining bound checked before accepting/reading the next source. Any read/permission/integrity/budget failure withholds all partial results. No new package/version/dependency, Windows API, unsafe block, capability or MCP tool.

Selected archive raw bytes must match strict existing intent receipts (schema/name/size/SHA256/intent), separately from full strict record validation. Shared health/verification scan requires named unique known fields, unsigned64bit integers, known operation/string outcome and LF framing with4096byte record limit. Empty history is structurally valid; full-but-valid history verifies structurally, with write capacity assessed separately by health. Correctly preserved corrupt history has snapshot_integrity=true but invalid_records/verified=false and exit1.

Schema1 safe JSON scope owner_audit_verification: fixed findings/remediation, requested count, ordinal source kind/bytes/valid-invalid counts/snapshot consistency, aggregate checks, explicit bounds/mutation_performed=false/not_assessed. No labels, paths, roots, digests, record bodies, timestamps, operation names or raw exception/parser text. Counts/sizes/kinds still reveal metadata. Verified exit0 only after all checks; structured invalid_request/missing/busy/inspection_limit/insecure_or_unavailable/invalid_records exit1 and clean stderr. Config/grant failures use existing safe stderr1; usage2 can echo argv. No partial successful source summaries on unavailable evidence.

## Verification matrix

- Explicit active/archive/both selections; unique labels/order/count bounds; duplicate/empty/traversal/Windows/hyphen input refusal.
- No-create missing store, required active anchor, unselected corrupt/missing snapshots not discovered.
- Strict full-history invalid arrays/bool integers/object outcomes/duplicate fields/unknown operations/framing, including invalid interior records beyond recent tail.
- Raw corrupt/non-UTF8 snapshot consistency distinguished from metadata success; changed/malformed/missing intent and raw mismatch fail closed.
- Actual 16MiB/source and32MiB aggregate boundaries; one-second lock contention; unavailable evidence never partial success.
- Unchanged evidence/configuration/entry bytes, private output both channels, existing grants enforced. macOS OS-denied network/writes/other-executables test exercises the real CLI, with its scope explicit.
- Unix selected snapshot/intent mode/hardlink/symlink refusal; Windows-native actual post-open snapshot/intent ACL modification tests require failure without data or ACL repair.
- Independent native JSON verifier rejects extra/raw fields, numeric booleans, duplicate fields, false claims and altered remediation. Actual downloaded binaries verify selected active/snapshot history, corrupt-preservation distinction, changed-intent/grant/selection/missing refusals, unchanged bytes and unknown MCP owner-tool refusal.

## Actual results

Local raw command evidence is retained under ignored work/p1-9 and curated in source-bound docs below. Initial RED: absent CLI subcommand and storage/audit APIs returned101; native independent summary verifier failed because missing. Initial package/workspace suites passed after implementation. Final corrected local-r3 fmt/locked check/all-target/strict Clippy/release checks exit0;206macOS Rust/0ignored and122tooling/0skipped observed. Rust1.89 all-target/all-feature check and206workspace tests, Actionlint, LinuxGNU all-target compile and WindowsMSVC strict Clippy also exited0. Foreign compilation will never be labeled native execution. Local candidate calibration records native_github_execution=false.

Current local strict cargo-audit0.23.0 / RustSec database `181bf75f2fc981102dbe7e47bd398bf2048cb57d`: exit0,0advisories/warnings/ignored findings. Notice inventory:158registry packages,96text blocks,0gaps, technical integrity true; legal approvalfalse. GET-only readiness exits1 for unchanged administrative/human gates (private reporting disabled, absent effective branch controls, seven decisions unreviewed). No settings changed and no approval invented. Native Linux/Windows and macOS CI results passed at the exact accepted source below.

## Review, limitations and release gates

One fresh read-only whole-change review found two important native acceptance gaps (no successful multi-snapshot ordering, no actual held-lock CLI refusal) and three small test/docs defects (missing selected-receipt coverage, CR/typed-operation counter behavior, aggregate-null explanation). Missing native controls and CR count mismatch were reproduced RED and all five corrected in one pass. Real local candidate/harness suite27/27 passed after fixes; the full applicable command bundle reran successfully (205Rust/122tooling,205MSRV,fmt/check/all-target/strictClippy/release/Actionlint/cross compile). No external assurance or second review is implied. Retain every original failing output and legitimate fix. Never relax permissions, remove a failing security test, waive advisory findings or restart workflows to conceal failure.

Rulings: keep verification inside the existing configured private store with active lock anchor (cost: copied snapshots/missing-active forensic import is unsupported); use authorized existing main checkout and retain scratch/evidence (cost: local in-progress visibility until checkpoint). Implementation choices were engineering decisions within the user task, not separate human approvals.

Read-time cooperative checks do not prove record authenticity, complete/tamper-evident history, cross-source chronology, de-duplication, reset completion, future writes, power-loss durability or client connectivity. Same-user/admin/SYSTEM/non-cooperating modification remains outside isolation. No merged timeline, chain/signature, automatic retention deletion or new execution grant. Synthetic tests never recover or alter maintainer/user audit history.

No newly qualified named-client session. Historical P1.5 Codex/Claude/OpenCode observations remain version/source-scoped and partial; Cursor unavailable, Gemini default trust blocked, OpenCodeV2/broader platforms untested. Native STDIO initialization/discovery/invocation/denial/redaction/shutdown verifies the server, not universal client compatibility.

Human security/contact/branch/license/contribution/publisher/provenance/assurance/client release gates remain unresolved. P1.9 engineering acceptance passed at the exact source below; named-client/public-release gates remain separate. Recommended P1.10: owner-reviewed private portable evidence bundles with bounded offline verification and explicit import/privacy/authenticity policy; no automatic export, deletion, signing or publication.

Local code/tests/examples/tools/workflows digest `503da83ac929a3d87ee96b76cae5d64fe6a3e8687004d9b85f3e7173dc62624f`. Sorted path/type/Git-mode/size/content inventory hashes symlink text without following; ignored work/outputs are excluded. Full source/accepted clean identities are added only after execution. Local206Rust/122tooling,0ignored/skips; native counts are independently evidenced below.

Final local evidence: [command/count records](docs/validation/2026-12-03/p1-9/local-r3/local-checks.json), [additional checks](docs/validation/2026-12-03/p1-9/local-r3/additional-checks.json), [security](docs/validation/2026-12-03/p1-9/local-r3/security-commands.json), [review/failure provenance](docs/validation/2026-12-03/p1-9/local-r3/README.md). Pre-review local records remain superseded history. All five review findings corrected; no deferred minor and no second review.

## First native CI failure — retained, not accepted

Source22382ae CI47105616213 failed native Linux job144250514990 in existing concurrent_writers_keep_whole_records: a worker unwrapped Store::open while other hot writers could hold its bounded startup-read lock. Exact original TimedOut/one-second failure and full job log retained; [failure provenance](docs/validation/2026-12-03/p1-9/failures/22382ae-linux-startup-contention.json). This source is not accepted, even though its native downloaded Linux job and other checks can pass. The correction prepares four independent handles before parallel writes, keeps every exact80unique-record assertion and the existing bounded append-timeout test driver, and adds forced startup-timeout/no-mutation/reopen coverage. No production timeout, ACL, retry or failure policy changes. The applicable full bundle reran successfully before corrected-source native execution.

Corrected-source local-r3 full bundle passed:206macOSRust/0ignored,122tooling/0skips,206MSRV, fmt/locked check/all-target/strictClippy/release/Actionlint and foreign compile checks all0. This supersedes205Rust local-r2 counts after the new startup-contention regression. Original failed CI and raw logs remain retained. Corrected-source native execution passed below; no deadline or security rule changed.

Read-only/no-mutation denotes no application write/create/append/reset/repair/permission change. Byte/entry preservation checks do not attest access-time or other host bookkeeping invariance. Source limits count selected raw history; each intent is separately bounded to4096bytes.

## Exact-source native acceptance — PASS

Accepted source `fa5a8c66dfec6c6177567a30a52b8a672b873511`, Git tree `7357c65413817d1f19044b830ed1d70de4c6d709`, clean complete source inventory aggregate `0693915d30bec917fb38959d5c067d3511d2899c0649261cdf82ea5445b1e1d9`, code/tests/examples/tools/workflows digest `503da83ac929a3d87ee96b76cae5d64fe6a3e8687004d9b85f3e7173dc62624f`. Actual execution and individual commands/artifact IDs/hashes are retained in the source-bound evidence, not inferred from local compilation.

- [CI 47106518802](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47106518802): completed/success at `fa5a8c66dfec6c6177567a30a52b8a672b873511`.
- [Security 47106518722](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47106518722): completed/success at `fa5a8c66dfec6c6177567a30a52b8a672b873511`.
- [Native downloaded-artifact verification 47106527844](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47106527844): completed/success at `fa5a8c66dfec6c6177567a30a52b8a672b873511`.

| Native host | Image / version / architecture | Rust passed / ignored | Tooling run / passed / skipped | Artifact ID | Archive SHA256 |
| --- | --- | --- | --- | --- | --- |
| linux | ubuntu26 / 20261122.9.1 / X64 | 205 / 0 | 122 / 122 / 0 | 15721096873 | `020283dfee6b226d842d9c3b2d1bcea752dfe31d10973eb781537d84f61d1ce7` |
| windows | win25-vs2026 / 20261123.321.1 / X64 | 192 / 0 | 122 / 117 / 5 | 15720172476 | `dbb93fb96e95b711d0125fb85c8c4073bd2f715e78650674dc0c9db790cd22da` |

Native compiler 1.100.1 (20ddd0171 2026-11-25). Windows security helper16/storage4 passed, included/repeated rather than extra unique workspace cases. Windows's five existing POSIX-only tooling skips remain explicit; all new applicable audit verification cases ran where applicable. No administrator/multi-account case or named-client session is inferred.

| CI job | Rust passed / ignored | Tooling run / skipped | Result |
| --- | --- | --- | --- |
| Native checks (macos-latest) | 206 / 0 | 122 / 0 | every command exit0 |
| Native checks (ubuntu-latest) | 205 / 0 | 122 / 0 | every command exit0 |
| Native checks (windows-latest) | 192 / 0 | 122 / 5 | every command exit0 |
| Rust 1.89 minimum (ubuntu-latest) | 205 / 0 | not part of MSRV job | every command exit0 |
| Rust 1.89 minimum (windows-latest) | 192 / 0 | not part of MSRV job | every command exit0 |

Runner image observations: `{"Native checks (macos-latest)": {"image": "macos-26-arm64", "version": "20261130.0538.1"}, "Native checks (ubuntu-latest)": {"image": "ubuntu-26", "version": "20261122.9.1"}, "Native checks (windows-latest)": {"image": "windows-2025-vs2026", "version": "20261123.321.1"}, "Rust 1.89 minimum (ubuntu-latest)": {"image": "ubuntu-26", "version": "20261122.9.1"}, "Rust 1.89 minimum (windows-latest)": {"image": "windows-2025-vs2026", "version": "20261123.321.1"}}`.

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

Both candidates passed immutable artifact download/checksum/archive traversal/payload/source identity before running only the extracted binary. Actual startup/version/help/config lifecycle, MCP STDIO initialization/discovery/invocation/denial/confinement/audit/redaction/clean EOF, Windows audit permission checks and existing onboarding/preview checks passed. New guide/fixture/notice payload hashes match the committed source bytes.

linux controlled capture comparison: metadata_controls_passed=True, legacy_corruption_observed=False; four rounds/method, exact stdout/stderr hashes retained. Legacy observations are diagnostic; current metadata controls and real-binary help assertions are mandatory.

linux selected offline audit verification: `{"active_and_archive": true, "actual_shared_lock_refusal": true, "both_output_channels_checked": true, "corrupt_preservation_not_schema_success": true, "evidence_config_unchanged": true, "explicit_selection": true, "independent_safe_summaries": true, "integrity_and_grant_denials": true, "missing_no_creation": true, "owner_verification_not_exposed_to_mcp": true, "status": "passed", "valid_snapshots_and_order": true}`.

linux owner audit recovery: `{"archive_preserved_after_runtime": true, "both_output_channels_checked": true, "configured_grant_denied": true, "consent_and_stale_hash_denied": true, "corrupt_diagnostic_redacted": true, "exact_raw_snapshot_and_intent": true, "health_no_mutation": true, "mcp_resumed": true, "missing_store_no_creation": true, "new_active_record_only": true, "original_bytes": 7625, "original_sha256": "84ebe48f6c06a27563ae2bcb523e8db7493f4ab75d05a9b5b755b2c09be390f8", "owner_recovery_not_exposed_to_mcp": true, "private_snapshots": {"recovery-native.jsonl": {"status": "passed", "unix_modes": {"directory": "0700", "file": "0600"}}, "recovery-native.receipt.json": {"status": "passed", "unix_modes": {"directory": "0700", "file": "0600"}}}, "resumed_inspection_and_audit_verified": true, "status": "passed"}`.

linux: extracted binary SHA256 `82e211b9f1502ca7e1d1e5e67dc1e80b5dc3783fb0c7d08e02098c0b41ad6767`; task context `{"audited_operations": 7, "cli_source_config_preserved": true, "confinement_and_read_denial": true, "fresh_changed_missing": true, "independent_sanitized_hashes": true, "metadata_only_audit": true, "new_audit_records": 28, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limits `[]`.

linux release-binary help stress: 32paired pipe/file rounds/64calls, complete matching bytes/required commands, binary SHA256 `82e211b9f1502ca7e1d1e5e67dc1e80b5dc3783fb0c7d08e02098c0b41ad6767`. This is current evidence, not a retrospective explanation of the initial P1.6 failure.

windows controlled capture comparison: metadata_controls_passed=True, legacy_corruption_observed=True; four rounds/method, exact stdout/stderr hashes retained. Legacy observations are diagnostic; current metadata controls and real-binary help assertions are mandatory.

windows selected offline audit verification: `{"active_and_archive": true, "actual_shared_lock_refusal": true, "both_output_channels_checked": true, "corrupt_preservation_not_schema_success": true, "evidence_config_unchanged": true, "explicit_selection": true, "independent_safe_summaries": true, "integrity_and_grant_denials": true, "missing_no_creation": true, "owner_verification_not_exposed_to_mcp": true, "status": "passed", "valid_snapshots_and_order": true}`.

windows owner audit recovery: `{"archive_preserved_after_runtime": true, "both_output_channels_checked": true, "configured_grant_denied": true, "consent_and_stale_hash_denied": true, "corrupt_diagnostic_redacted": true, "exact_raw_snapshot_and_intent": true, "health_no_mutation": true, "mcp_resumed": true, "missing_store_no_creation": true, "new_active_record_only": true, "original_bytes": 7625, "original_sha256": "be001b3f920e3948c06cb85e3a218613e91f700b3314c74c99c13c589abb51eb", "owner_recovery_not_exposed_to_mcp": true, "private_snapshots": {"recovery-native.jsonl": {"limitation": "Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired", "policy": "protected-current-user-only", "private_acl_enforced": true, "status": "passed", "windows_acls": {"directory": {"current_user_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "owner": "runnervmop6rv\\runneradmin", "owner_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "protected": true, "rules": [{"inheritance": 0, "inherited": false, "mask": 2032127, "propagation": 0, "sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "type": "Allow"}]}, "file": {"current_user_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "owner": "runnervmop6rv\\runneradmin", "owner_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "protected": true, "rules": [{"inheritance": 0, "inherited": false, "mask": 2032127, "propagation": 0, "sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "type": "Allow"}]}}}, "recovery-native.receipt.json": {"limitation": "Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired", "policy": "protected-current-user-only", "private_acl_enforced": true, "status": "passed", "windows_acls": {"directory": {"current_user_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "owner": "runnervmop6rv\\runneradmin", "owner_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "protected": true, "rules": [{"inheritance": 0, "inherited": false, "mask": 2032127, "propagation": 0, "sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "type": "Allow"}]}, "file": {"current_user_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "owner": "runnervmop6rv\\runneradmin", "owner_sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "protected": true, "rules": [{"inheritance": 0, "inherited": false, "mask": 2032127, "propagation": 0, "sid": "S-1-5-21-2315611937-1800655502-2561009274-500", "type": "Allow"}]}}}}, "resumed_inspection_and_audit_verified": true, "status": "passed"}`.

windows: extracted binary SHA256 `dad612132712486039a27b2e745e46ef702fd63147485ebbd6d02cce1425b722`; task context `{"audited_operations": 7, "cli_source_config_preserved": true, "confinement_and_read_denial": true, "fresh_changed_missing": true, "independent_sanitized_hashes": true, "metadata_only_audit": true, "new_audit_records": 28, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limits `["Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired"]`.

windows release-binary help stress: 32paired pipe/file rounds/64calls, complete matching bytes/required commands, binary SHA256 `dad612132712486039a27b2e745e46ef702fd63147485ebbd6d02cce1425b722`. This is current evidence, not a retrospective explanation of the initial P1.6 failure.

Hosted strict audit cargo-audit 0.23.0, current DB `181bf75f2fc981102dbe7e47bd398bf2048cb57d`, exit0: no advisories/warnings/ignored findings. Notices158packages/96blocks/0gaps, technical integrity/completeness true, legal approvalfalse. PR-only dependency review is skipped on push; strict audit actually ran. GET-only readiness exit1 retains disabled private reporting/absent effective branch controls and seven unreviewed human decisions. Source gate exit0 grants no release authority. No settings changed.

Native engineering acceptance PASS is source-specific. Named clients remain PARTIAL/historical P1.5, public-release readiness FAIL, original P1.6 capture attribution is not retroactively proven; current Windows harness corruption is reproduced and corrected. No universal client compatibility, full secret detection, atomic snapshot, legal/security approval, human onboarding-time result or public release is claimed. Proposed P1.10 adds owner-reviewed private portable evidence bundles with explicit import/privacy/authenticity limits; no automatic deletion or execution grant.

[Exact-source inventory](docs/validation/2026-12-03/p1-9/fa5a8c6/source-inventory.json) and [actual runner/command/artifact/selected-verification evidence](docs/validation/2026-12-03/p1-9/fa5a8c6/acceptance-summary.json). This follow-up changes only report/evidence/docs; final main will be independently executed, with its result delivered separately in outputs only after it runs. No personal audit history was used or altered.

First22382ae CI was cancelled by the corrected main push after its retained failed Linux job; native run47105624955 was explicitly cancelled as superseded to unblock corrected-source execution. Original metadata/cancellation and full raw diagnostics remain retained; neither cancelled run is a pass.

Windows held-lock test uses the documented [Python msvcrt.locking byte range API](https://docs.python.org/3/library/msvcrt.html#msvcrt.locking) against the existing [Windows LockFileEx range semantics](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-lockfileex). Native observations, not API documentation alone, establish the busy refusal for this source.

Local owner walkthrough: nine actual commands on synthetic fixtures verified missing/no-create, separate owner initialization, active/all-selected/archive-only success, duplicate/unsafe refusal, unchanged evidence/config and absent private identifiers in verifier output. Walkthrough source22382ae and its command/exits are explicitly retained separately from accepted corrected-source proof; this is local calibration, not native GitHub execution.
