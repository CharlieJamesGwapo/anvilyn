# ANVILYN P1.3 native security acceptance report

Date:2026-12-03 (Asia/Manila).

## Acceptance decision

**PASS — native engineering acceptance for the implemented P1.1/P1.2 read-only source at `c38cb76c4b63ac017c1bb345848b1b13fd337b35`.** Linux/Windows execution, Windows audit ACL tests and downloaded/extracted native binaries are now evidenced. The earlier local BLOCKED checkpoint is retained. The first submitted implementation passed all required workflows; no CI implementation/workflow failure needed a fix.

**Public-release readiness remains FAIL / human decisions pending.** Native tests do not enable private reporting, establish branch policy, complete notices or provide legal/security/signing approval. No publishing, release, package publication, signing, tags, deployment or security-setting change occurred. CI candidate/evidence artifacts are validation only.

This evidence/documentation follow-up does not change product code/tests/examples/manifests/scripts/workflows. Its final-main verification is recorded in the delivered output report and GitHub runs, separately from this exact accepted implementation checkpoint.

## Exact source and authorization

Owner approval superseded the earlier no-commit/no-push/no-upload restriction. Commit `c38cb76c4b63ac017c1bb345848b1b13fd337b35` was pushed to main by fast-forward from9450d4feb68bae99f17836f4b5fdf40ac89729ec. No project work was reset, stashed, cleaned or discarded; ignored caches/build outputs remained local.

- Accepted commit: `c38cb76c4b63ac017c1bb345848b1b13fd337b35`; Git tree `e7f894754ba2509e74611a676f9fc53aab165124`.
- Clean source inventory aggregate: `0f4a6b8bcdf43e898ebf78b37218533b03ba22a440c6e5e68140a4e52cd677c1`. [Per-file inventory](docs/validation/2026-12-03/p1-3/c38cb76/source-inventory.json) records path/type/Git-style mode/byte count/SHA256, with links hashed as link text.
- Code/examples digest: `bc9dca2ffb3c9b22ad4847be3778b4b1b9e3905a615892e2183d2ad184e5845c`. The canonical-record algorithm and scope are recorded in the preserved inventory/checkpoint. Ignored work/outputs are excluded.
- Both hosted candidates report the exact accepted source_revision and source_dirty=false. Builder/checksum/payload and immutable artifact identities were checked before execution.
- [Historical local checkpoint](docs/validation/2026-12-03/p1-3/local-checkpoint-report.md) preserves original local matrices/hashes and BLOCKED rationale. It is not relabeled as hosted evidence.

## Exact-revision workflows

- [CI 47024987582](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47024987582): completed/success at `c38cb76c4b63ac017c1bb345848b1b13fd337b35`.
- [Security 47024987438](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47024987438): completed/success at `c38cb76c4b63ac017c1bb345848b1b13fd337b35`.
- [Native downloaded-artifact verification 47024990462](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47024990462): completed/success at `c38cb76c4b63ac017c1bb345848b1b13fd337b35`.

`python3 scripts/release_gate.py --repository CharlieJamesGwapo/anvilyn --sha c38cb76c4b63ac017c1bb345848b1b13fd337b35` exited0 after all three gates passed. It is read-only acceptance verification, not release publication. The conditional PR-only dependency-review job was skipped on push; the strict dependency audit did run. No required check used continue-on-error or an advisory/warning waiver.

## Platforms, real counts and runners

| Platform | Actual image/version/architecture | Rust workspace tests | Tooling tests | Result |
| --- | --- | --- | --- | --- |
| Linux | ubuntu26 / 20261129.15.1 / X64 | 123,0 ignored | 77 run, 77 passed, 0 skipped | PASS |
| Windows | win25-vs2026 / 20261123.321.1 / X64 | 115,0 ignored | 77 run, 72 passed, 5 skipped | PASS |

Native installation logs report Rust1.100.1 (20ddd0171 2026-11-25), with the1.100.1 toolchain active from rust-toolchain.toml; packaged Cargo metadata also reports1.100.1. Linux platform/kernel observation: 7.0.0-1018-aws; Windows: 2025Server. These are tested runner images, not every OS release/filesystem/account.

Hosted macOS CI, macos-26-arm64/image20261123.0526.1, passed124 Rust/0 ignored and77 tooling/0 skipped. Local pre-push Mac formatting/check/all-target/strict Clippy/release/124 Rust/77 tooling and Actionlint passed. Doctest invocations passed with zero cases.

- Rust 1.89 minimum (ubuntu-latest): 123 passed,0 ignored; workspace/all-target checks and tests exit0.
- Rust 1.89 minimum (windows-latest): 115 passed,0 ignored; workspace/all-target checks and tests exit0.

Counts are per invocation, not sums across reruns. Linux excludes the macOS-only OS-denial harness. Windows has its own applicable cfg cases, including native ACLs and missing Git; excluded cases are not counted as passed. Windows tooling runs77:72 pass and five explicit POSIX-only skips (executable-mode provenance, project-local executable selection, external command proxy, symlink command-proxy selection, lazy-fetch transport-helper fixture). [Actual counts/skips](docs/validation/2026-12-03/p1-3/c38cb76/acceptance-summary.json).

## Required native commands and exits

Actual original argv/durations/counts are retained in per-platform checks.json and CI summaries. These commands execute native host tools, not foreign compilation substitutes.

| Platform | Command | Exit |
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

Windows preflight `cargo test --locked -p anvilyn-windows-security --lib` exited0:13 passed/0 ignored. The same13 helper tests and three storage ACL integrations are included in the115-test workspace count, not added again. Actual native Ubuntu/Windows Rust1.89 checks/tests independently passed. Actionlint ran locally/exit0; workflow YAML was preserved.

## Windows ACL and filesystem evidence

Actual Windows SDK/helper13 and storage integration3 passed: protected current-user creation, retained-handle owner/every-ACE/DACL checks, insecure-store rejection, normalization/extra-principal cases, anonymous identity refusal, API failure paths and concurrency. No security expectation was removed or reduced.

The extracted Windows candidate's audit directory and file have owner=current authenticated SID, protected=true, exactly one explicit Allow ACE for that SID, mask2032127 (0x1f01ff/FullControl), no inherited entries, inheritance/propagation flags0. No additional SYSTEM/Administrators ACE is granted. Existing insecure directory/file fixtures were rejected with unchanged bytes/security snapshots. Windows Unicode/space/absolute-config paths, drive/UNC/device/ADS/trailing-name/traversal denials passed. External symlink creation and escape denial passed on this runner, not skipped.

Linux extracted audit modes were0700/0600. Both platforms passed audit outcome/redaction, denial, confinement and EOF shutdown. This is not an OS sandbox or a boundary against administrators, SYSTEM or malicious same-SID processes. [Linux execution](docs/validation/2026-12-03/p1-3/c38cb76/linux-execution.json), [Windows execution](docs/validation/2026-12-03/p1-3/c38cb76/windows-execution.json), [ACL preflight](docs/validation/2026-12-03/p1-3/c38cb76/windows-acl-preflight.json).

## Doctor and simulation security matrix

| Behavior | Result | Actual scope |
| --- | --- | --- |
| Doctor structured findings/schema, example, startup/shutdown | PASS | Native process/API cases on both platforms; extracted optimized Doctor readiness/lifecycle |
| Malformed/escalated config/policy, redaction, safe error/exit1 | PASS | Actual native cases, no premature audit on early failure |
| Missing optional Git | PASS on Windows | Real PATH-empty Windows regression executed; WARN/exit0, no Git execution |
| No automatic repair | PASS | Native Unix mode/history cases and Windows insecure-store byte/security preservation |
| Corrupt/full audit, failed stop persistence | PASS | Native tests require readyfalse and preserve prior/startup records |
| Unavailable checks/unsupported hosts | Explicit limitation | Named-client/advisory/provider checks remain not_assessed; unsupported-backend branch not executed on an unsupported host |
| Simulation allow/deny/unknown/missing grant/read/Git switches | PASS | Same evaluator as authorize, actual native API/CLI cases |
| Strict workflow schema/object-only input/bounds | PASS | Native root/step array, duplicate/unknown/type/trailing/deep JSON and64KiB/128-step regressions |
| Stable JSON/exits/redaction/no mutations/grants | PASS | Actual native snapshots, unchanged config/corrupt audit, no Runtime/audit initialization or arbitrary-value echo |
| No tools/MCP/other-program/explicit network calls | PASS at implemented scope | Pure simulator/early CLI dispatch plus native no-effect cases; OS network/write/other-exec denial harness additionally passed on macOS, not claimed on Linux/Windows |
| Approval-required execution | Not implemented / not claimed | Read-only tools need no approval; unsupported sensitive requests denied, approval_grantedfalse; no fabricated pending/actual approval |
| Resource/actual runtime success after simulated allow | Not simulated | Invocation must reauthorize and validate args/resources/audit/integrations |

Simulation remains a bounded capability-request list, not executable workflow syntax. Doctor writes normal private lifecycle metadata; simulation does not create Runtime/audit. Safe fixed messages and protocol-only stdout/stderr logging remain intact. No new dependency or unsafe application code was added; the Windows helper remains the unsafe isolation boundary.

## Downloaded archive/executable identity

| Platform | Immutable artifact ID | Archive SHA256 | Extracted executable SHA256 |
| --- | --- | --- | --- |
| Linux | 15681230981 | `da8f10f90181b84f607b5d1d53b3d2da45a05cb123740ad16e02de3bf805c8bf` | `ccaf3d225d8ffb9212ec376d0b26c59306fa11472ab6f9f0a974e2acc11a55d7` |
| Windows | 15680354245 | `d902f4eedeb10a3d570c914608310baadb15c4fa5812d29b5186cdb0600b295c` | `46d26fc247ec5b5a2b2ff4f25a8695b288e627d97250c19fe557f8d15aa01653` |

Each hosted job built/packaged clean source, uploaded a validation candidate, downloaded its exact artifact ID, checked outer ZIP/builder/sidecar/payload identity and executed only the extracted native binary. Both passed version/help/init no-overwrite, Unicode/space/absolute config, lifecycle, read-only inspection, MCP discovery/invocation/denial, confinement/portable paths, symlink escape denial, audit/redaction/security and clean EOF. Curated execution/download/package/build-info metadata is versioned with this report. These are CI artifacts, not public releases/signed distributions; hashes provide integrity rather than publisher authenticity.

## MCP compatibility

Actual STDIO/extracted-binary tests passed on native Linux/Windows: all ten read-only tools discovered, safe invocation/denial/confinement/audit/redaction/EOF and protocol-only stdout. Named clients were not newly tested. Historical CodexCLI0.144.6, ClaudeCode2.1.293 and OpenCode1.18.27 evidence remains version/scenario scoped in CLIENT_VALIDATION; Cursor/Gemini and new model/UI/named-client flows remain untested. Universal compatibility is not claimed.

## Dependency security and release blockers

Hosted strict audit: cargo-audit 0.23.0, DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`, exit0; vulnerabilitiescount0, warnings{}, ignorelist[]. No finding was ignored/suppressed/downgraded. Metadata/notice inventory ran; this is point-in-time known-advisory checking, not proof of dependency safety or independent assurance.

Notice coverage matches158 registry packages/nine workspace packages, but text is still missing for winapi-i686-pc-windows-gnu 0.4.0 and winapi-x86_64-pc-windows-gnu 0.4.0; legal approvalfalse. Notice completeness remains a release gate even though inventory consistency passes.

Read-only maintainer readiness exited1: private vulnerability reporting disabled; no effective main branch controls/required checks observed; two notice-text gaps. Human responders/conduct recipient, branch review/bypass/admin policy, license/distribution clearance, intended-client acceptance, independent assurance and publisher/signing/provenance decisions remain pending. No contacts, approvals or settings changes were invented. [Readiness](docs/validation/2026-12-03/p1-3/c38cb76/maintainer-readiness.json), [audit](docs/validation/2026-12-03/p1-3/c38cb76/security-audit.json).

## Changes, evidence and next milestone

All reviewed Doctor/simulation source/tests/examples/docs and historical local checkpoints were committed/pushed. No implementation failure occurred in the hosted round, so no fix narrative is fabricated. Earlier P1.2 schema red→green history remains historical, not a new CI failure. Raw artifacts/job logs stay under work/p1-3-push; curated source/run/job/command/ACL/archive/audit JSON is versioned under docs/validation/2026-12-03/p1-3/c38cb76/.

P1.3's implemented-source native gates are closed at this revision. Recommended P1.4: human maintainer/legal/reporting/review-policy closure under appropriate separate authorization, plus fresh intended-client acceptance. Unsupported approval/workflow/provider/graph/replay features remain deferred until their architecture is reviewed. No release/publication/signing/tag/deployment authority is implied.
