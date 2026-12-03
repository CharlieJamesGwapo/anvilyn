# ANVILYN P1.7 task-context acceptance report

Date:2026-12-03 (Asia/Manila).

## Decision

**Local and native engineering acceptance: PASS at `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`. Intended-client acceptance: PARTIAL / historical P1.5. Public-release readiness: FAIL / human decisions pending.** Authorized unsigned source commits/push and native CI; no publishing/signing/tags/deployment/security-setting changes. Prior platform results do not validate this implementation.

## Source identity

Started clean main `b8ec5a7eb6474806839b6ec669e4bfe4f20894cb`. Existing work preserved without reset/clean/stash/deletion. Local dirty implementation digest `3bbd89485be8455bf7df539baaa300faa91f52d67fc0612318e7c701584b908c`; release executable SHA256 `b149b72a04e7038a19a25bf38c413b16a09c7cf7a1ddf1bd269ae7ef9e629809`. Full clean commit/tree/inventory and native runner details are added only after execution. Inventory hashes sorted path/type/Git-mode/size/content records; links hash link text without following, ignored work/outputs excluded. Code digest includes crates/scripts/examples/workflows/Cargo files; report/evidence docs excluded.

## Implemented functionality

- Owner `context plan --task TEXT [--max-files N] [--max-bytes N]`: bounded literal path/content ranking, deterministic ties over observed files, one attributed excerpt/source with original line range, fixed reasons, source/excerpt/root receipts, stats and explicit truncation/omission flags. No model, index service, Git/shell operation or new MCP tool.
- `context verify PLAN_OR_DASH`: strict64KiB object/field/duplicate/type/hash/range/counter validation; reapply current root/grants/exclusions/depth/per-file/global limits. Index-only fresh/changed/unavailable output does not reflect hostile paths/text/hashes. Only nonempty all-fresh exits0. Completed mismatch returns report/exit1 without a false invalid-input error. Actual failures safely exit1; clap usage2may echo argv.
- Real owner config and context/search/read grants required. Existing Runtime project_context operation records mandatory private lifecycle/started/final metadata and shutdown; audit failure remains fail closed. Success means evaluation completed, not every receipt fresh. Legacy context and ten-tool MCP ceiling unchanged. No source/config repair, automatic grants, client invocation/trust change or provider request.
- Policy retains confined no-follow handles and shared measured I/O. Reads cap4MiB consumed, including partial/error reads and charged per-file probes, with at most one final global probe byte. Directory errors retain examined counts; physical entries cap min(owner,1024) plus one probe, candidate files256, depthowner<=12, each fileowner<=1MiB. Excerpts<=1024bytes/fourlines, totaltext<=32768, selectedfiles<=32/owner, completeJSON<=65536.
- Sanitized lines remove controls except tabs before existing heuristic filtering. Hidden values hash as null placeholders, not raw secrets. Root hash binds canonical UTF8 path. These are scope/freshness checks, not signatures, anonymity, raw identity, object lineage or an atomic snapshot. See [context guide](docs/CONTEXT_PLANNING.md).
- Existing sha2 workspace dependency reused; Cargo.lock adds one edge, no registry package/version. No new unsafe code, runtime capability, workflow permission/action pin or license change. Packaged guide stays within unchanged64-member archive cap.

## Actual local validation

[Commands and test counts](docs/validation/2026-12-03/p1-7/local/local-checks.json), [MSRV/lint/cross-check commands](docs/validation/2026-12-03/p1-7/local/local-additional-checks.json), [security commands](docs/validation/2026-12-03/p1-7/local/security-commands.json), [identity](docs/validation/2026-12-03/p1-7/local/local-identity.json).

macOS ARM64: cargo fmt --all -- --check; cargo check --workspace --locked; all-target/all-feature locked check; strict Clippy all-target/all-feature locked -D warnings; cargo test --workspace --locked; cargo build --release --locked -p anvilyn-cli; Python tooling tests. All exit0:168Rust/0ignored,113tooling/0skipped. Rust1.89 all-target compilation and168workspace tests exit0. Actionlint exit0; LinuxGNU all-target compilation and WindowsMSVC strict Clippy exit0 are compilation, not native execution. Local harness calibration labels native_github_execution=false; no false hosted pass.

## Security and correctness matrix

| Case | Actual local result |
| --- | --- |
| Unique literal path/content scoring, deterministic ordering, original lines and fixed hash vectors | PASS |
| UTF8 clipping, four-line/excerpt/total/wire budgets, depth/entries/256file/4MiB caps | PASS |
| Nonexact remaining scan allowance, partial I/O errors, failed enumeration/sibling attempts | PASS; measured bytes/entries retained; explicit scan_bytes cause |
| Sensitive/control-obfuscated lines and secret-value-only changes | Hidden values omitted from excerpt/digest; shareable changes detected; hidden-only changes intentionally fresh |
| Strict unknown/duplicate/array-shaped/malformed/oversized receipts, invalid hash/range/counters | FAIL CLOSED |
| Fresh/edited/missing/deleted/source-outside-excerpt, different root, narrowed depth/exclusions/current grants | Expected fresh/changed/unavailable/denied statuses and exit codes |
| Traversal/absolute/symlink sources, invalid UTF8, denied read | No unauthorized data/receipt echo; Unix symlink case platform-specific |
| Legacy context, real Runtime audit and no source/config mutation or silent repair | PASS |
| Corrupt audit and capability failures | FAIL CLOSED; history preserved |
| Downloaded-candidate independent fixed hashes and audit-delta negative guards | PASS in local calibration; actual hosted results below |

## Failures, review and fixes

[Original RED and failure logs](docs/validation/2026-12-03/p1-7/local/README.md) are retained with raw/curated hashes. Missing policy/core/CLI/native/payload APIs failed before implementation. A six-level160-character fixture hit macOS PATH_MAX during setup; five levels still trigger the complete JSON report cap and test it explicitly. One independent review found fourP2 and twoP3 findings: partial/error read bytes refunded, failed enumeration entries refunded, nonexact scan omission unflagged, historical audit success masking missing new context events, misleading invalid-input stderr on valid mismatch, inconsistent receipt counters. Each was reproduced RED, fixed and regressed, then full checks rerun. No security test, finding, grant or lint was suppressed. Strict Clippy caught a collapsible nested condition after fixes; corrected without an allow. No second review/external assurance is claimed.

## Native infrastructure and clients

Existing immutable-action least-privilege CI runs Linux/macOS/Windows and MSRV. Separate Security performs current strict RustSec audit/notices, PR-only dependency review and evidence retention. Manual native workflow builds/packages source-bound candidates, downloads exact immutable artifact IDs, checks checksum/payload/source provenance before actual extracted Linux/Windows execution. New native tests independently compute synthetic view/excerpt/root hashes, test fresh/changed/missing/traversal/root/current-read denial, unchanged source/config and exactly28new ordered metadata records for seven operations, without accepting old legacy audit success. Existing MCP/ACL/confinement/redaction/shutdown and32paired pipe/file help rounds/64invocations remain enforced.

No new named-client/model/provider session in P1.7. P1.5 c0388d9 observations remain historical/partial: Codex backend scenarios with incomplete relay teardown in one session; Claude discovery/audit with teardown/invocation incomplete; OpenCodeV1 discovery/shutdown, invocation untested. Cursor unavailable; Gemini0.72 blocked by untrusted-workspace policy; OpenCodeV2/broader UI/model/reconnect/client-platform cases untested. Server protocol tests do not qualify all clients. The optional P1.5 keytar maintenance warning remains outside production dependencies.

## Security findings, release blockers and next milestone

Local strict cargo-audit0.23.0 uses DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`, exit0, zero advisories/warnings/ignored findings. Notices158registry packages/96text blocks/0gaps, integrity/completeness true, legal approvalfalse. GET-only maintainer readiness exits1: private vulnerability reporting disabled and effective branch controls absent; seven human reviews remain unreviewed. No settings changed or legal/security approval invented.

Original P1.6 source3be507a Windows help-output failure remains unexplained and an open release-quality investigation; later repeated-help passes do not establish a root cause or fix. Also open: intended-client scopes, human security/contact/contribution/license/publisher/signing/provenance/assurance decisions, external audit and human onboarding trials. Redaction is heuristic, project content remains untrusted, hard links/same-user/admin/OS mounted-filesystem behavior are outside the application boundary; saved receipts contain excerpts and require owner protection. Empty plans do not prove global search; empty receipts cannot claim fresh.

Recommended P1.8: design audit resilience with explicit owner-approved retention/recovery, evidence preservation and fail-closed tests; retain original help investigation before public release. No automatic audit-history deletion or new execution grant follows from this proposal.

## Initial native failure and capture investigation — not accepted

Source384082605527278b69b0332f71ee75eb9e1f9942: CI47076283948 and Security47076284422 passed; native47076284086 Linux passed but Windows failed the mandatory repeated-help comparison at round26. File capture omitted inspect/context/skills/audit/security while pipe capture was complete; exit0 alone was insufficient. Windows155Rust and ACL checks passed, but later packaging/download acceptance did not execute. Original [failure/evidence](docs/validation/2026-12-03/p1-7/capture-correction/README.md) retained; no failed result is relabeled.

Investigation found live output-limit monitoring queried child-owned shared cursors via Python tell, which uses seek on Windows. Replace those calls only with os.fstat metadata size; preserve bounds and exact32-pair assertions, keep Rust/Clap/permissions unchanged. Three meaningful regressions prohibit cursor queries, preserve cursor and reject oversized metadata. A controlled native workflow probe compares legacy-tell and metadata capture, retaining all synthetic bytes/hashes; legacy observations are diagnostic, metadata controls mandatory. This tests a harness hypothesis, not yet proof of the historical underlying cause. CPython3.12.10 fileio.c and Microsoft _lseeki64 docs support the API distinction; no dependency blame is claimed.

Latest local validation-r4:168Rust/0ignored,116tooling/0skipped, MSRV168 and all fmt/check/all-target/strictClippy/release/Actionlint/foreign-target compilation checks exit0. macOS controlled probe: four rounds/method with complete65536-byte stdout/stderr, no legacy corruption. Corrected implementation digest `4d6a3e54ba77c0517c6b1dc6cb0723462fc00ea82b03d842e04363fa79f29d6f`. New exact-source Windows/native acceptance remains pending. First NoCursor green attempt failed at macOS /var fixture symlink, corrected by resolving the temporary root; original failure retained.

## Controlled Windows capture evidence and separate lock-contract failure

Source5490b3af32f195a0e4d5332ab1e374c4064e8119 native run47079003925: Windows synthetic legacy cursor polling corrupted stdout in all four rounds (63808/65280/61184/65344bytes instead of65536); all four metadata controls preserved exact65536-byte stdout and stderr hashes. This reproduces a Windows harness mechanism and supports replacing live seek/tell with metadata; it does not instrument the original P1.6 event retroactively. See [retained evidence](docs/validation/2026-12-03/p1-7/storage-contract/README.md). CPython [tell implementation](https://raw.githubusercontent.com/python/cpython/v3.12.10/Modules/_io/fileio.c) and [Microsoft seek semantics](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/lseek-lseeki64) document that distinction.

That Windows job then failed an existing concurrent-writer storage test before release build: one append reached the enforced one-second lock acquisition deadline. Failing stack/result retained. This is a legitimate bounded error, inconsistent with the test's unconditional success assumption under four hot durable writers. Production storage, ACL inspection and deadline remain unchanged. Only test code retries the exact lock-acquisition TimedOut under a finite ten-second per-record deadline; any other error or exhausted deadline fails. All80exact records must exist once, with no duplicates/missing records, and the forced-contention test now proves failed acquisition produced no record before successful retry. This preserves fail-closed behavior and strengthens integrity assertions; no automatic runtime retry or lock/security relaxation was added.

Latest local validation-r6 passed168Rust/116tooling, zero ignored/skipped, MSRV168 and all formatting/check/all-target/strictClippy/release/Actionlint/foreign compilation gates. Actual new-source native acceptance is still required.

## Exact-source native acceptance — PASS

Accepted source `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`, Git tree `72689c5648a4965e0d04115c44b9db9e5126e999`, clean complete source inventory aggregate `bfe8d2f9129ff2fc4660eca55b47287c7e4102726c3590a0368edc83e551bec0`, code/tests/examples/tools/workflows digest `256eaa5912744f129c7e6d75772f25304c739175a8553bf936cbb18b94f1c12f`. Actual execution and individual commands/artifact IDs/hashes are retained in the source-bound evidence, not inferred from local compilation.

- [CI 47080133519](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47080133519): completed/success at `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`.
- [Security 47080133543](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47080133543): completed/success at `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`.
- [Native downloaded-artifact verification 47080143858](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47080143858): completed/success at `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`.

| Native host | Image / version / architecture | Rust passed / ignored | Tooling run / passed / skipped | Artifact ID | Archive SHA256 |
| --- | --- | --- | --- | --- | --- |
| linux | ubuntu26 / 20261122.9.1 / X64 | 167 / 0 | 116 / 116 / 0 | 15705961644 | `471dba89184357d3d120f10c2b8a7b34a159e12e72c3db4878eafb8a122c75c9` |
| windows | win25-vs2026 / 20261123.321.1 / X64 | 155 / 0 | 116 / 111 / 5 | 15707240710 | `f297af9747b60af5e6a987520839464e1d626d2fa2c8bf8bcd220e8500460446` |

Native compiler 1.100.1 (20ddd0171 2026-11-25). Windows security helper13/storage3 passed, included/repeated rather than extra unique workspace cases. Windows's five existing POSIX-only tooling skips remain explicit; all new context cases ran where applicable. No administrator/multi-account case or named-client session is inferred.

| CI job | Rust passed / ignored | Tooling run / skipped | Result |
| --- | --- | --- | --- |
| Native checks (macos-latest) | 168 / 0 | 116 / 0 | every command exit0 |
| Native checks (ubuntu-latest) | 167 / 0 | 116 / 0 | every command exit0 |
| Native checks (windows-latest) | 155 / 0 | 116 / 5 | every command exit0 |
| Rust 1.89 minimum (ubuntu-latest) | 167 / 0 | not part of MSRV job | every command exit0 |
| Rust 1.89 minimum (windows-latest) | 155 / 0 | not part of MSRV job | every command exit0 |

Runner image observations: `{"Native checks (macos-latest)": {"image": "macos-26-arm64", "version": "20261130.0538.1"}, "Native checks (ubuntu-latest)": {"image": "ubuntu-26", "version": "20261122.9.1"}, "Native checks (windows-latest)": {"image": "windows-2025-vs2026", "version": "20261123.321.1"}, "Rust 1.89 minimum (ubuntu-latest)": {"image": "ubuntu-26", "version": "20261122.9.1"}, "Rust 1.89 minimum (windows-latest)": {"image": "windows-2025-vs2026", "version": "20261129.326.1"}}`.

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

linux: extracted binary SHA256 `5cc653502fc40ec07535e273fea16c42d3df1da06a3642b7f3a6e6be1d4c0687`; task context `{"audited_operations": 7, "cli_source_config_preserved": true, "confinement_and_read_denial": true, "fresh_changed_missing": true, "independent_sanitized_hashes": true, "metadata_only_audit": true, "new_audit_records": 28, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limits `[]`.

linux release-binary help stress: 32paired pipe/file rounds/64calls, complete matching bytes/required commands, binary SHA256 `5cc653502fc40ec07535e273fea16c42d3df1da06a3642b7f3a6e6be1d4c0687`. This is current evidence, not a retrospective explanation of the initial P1.6 failure.

windows controlled capture comparison: metadata_controls_passed=True, legacy_corruption_observed=True; four rounds/method, exact stdout/stderr hashes retained. Legacy observations are diagnostic; current metadata controls and real-binary help assertions are mandatory.

windows: extracted binary SHA256 `ce5be11c059ff0d0c8233d16ce17fd20725ab0d31227371275ef5862984a4e36`; task context `{"audited_operations": 7, "cli_source_config_preserved": true, "confinement_and_read_denial": true, "fresh_changed_missing": true, "independent_sanitized_hashes": true, "metadata_only_audit": true, "new_audit_records": 28, "status": "passed"}`; onboarding `{"actual_audit_records": 2, "capability_decisions": 10, "configuration_preserved": true, "fixture_grants_verified": true, "lifecycle_recorded": true, "status": "passed"}`; preview `{"client_executed": false, "native_toml_syntax": "passed", "no_project_changes": true, "schemas": 6, "status": "passed"}`; symlink `{"external_directory_denied": true, "status": "passed"}`; platform limits `["Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired"]`.

windows release-binary help stress: 32paired pipe/file rounds/64calls, complete matching bytes/required commands, binary SHA256 `ce5be11c059ff0d0c8233d16ce17fd20725ab0d31227371275ef5862984a4e36`. This is current evidence, not a retrospective explanation of the initial P1.6 failure.

Hosted strict audit cargo-audit 0.23.0, current DB `469edb06225dcd3108eb63c4280b8818a22af072`, exit0: no advisories/warnings/ignored findings. Notices158packages/96blocks/0gaps, technical integrity/completeness true, legal approvalfalse. PR-only dependency review is skipped on push; strict audit actually ran. GET-only readiness exit1 retains disabled private reporting/absent effective branch controls and seven unreviewed human decisions. Source gate exit0 grants no release authority. No settings changed.

Native engineering acceptance PASS is source-specific. Named clients remain PARTIAL/historical P1.5, public-release readiness FAIL, original P1.6 capture attribution is not retroactively proven; current Windows harness corruption is reproduced and corrected. No universal client compatibility, full secret detection, atomic snapshot, legal/security approval, human onboarding-time result or public release is claimed. Proposed P1.8 audit resilience requires explicit owner-approved recovery/retention while preserving evidence and fail-closed behavior.

[Exact-source inventory](docs/validation/2026-12-03/p1-7/f87f2c4/source-inventory.json) and [runner/commands/artifact evidence](docs/validation/2026-12-03/p1-7/f87f2c4/acceptance-summary.json). This follow-up changes report/evidence/docs only; final pushed-main execution is recorded separately in the delivered outputs to avoid claiming unexecuted future revisions.

Final disposition of observed failures: legacy cursor-polling corruption is directly reproduced by Windows synthetic controls and removed from active capture helpers; metadata controls and current exact-output native assertions passed. The original P1.6 run lacked equivalent instrumentation, so historical attribution remains limited. The separate audit failure was an incompatible unconditional-success test assumption; only its finite driver and exact/no-write assertions changed, with production storage bytes/deadline/ACL unchanged. Source5490b3a CI was cancelled when superseded by the corrected source; it is not reported as a pass.

Documented release-binary quickstart actually executed on local macOS: task greeting selected README.md line21 and src/index.js lines2-4;2403serialized bytes/590excerpt bytes/twofiles, then full report via stdin verified all-fresh, both exit0. This is a fixed synthetic literal-selection observation, not semantic relevance, human timing or platform-wide benchmarking. Local binary hash and exact plan argv are retained in local-quickstart.json under the accepted-source evidence folder.
