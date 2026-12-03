# ANVILYN Milestone 8C validation report

> Authorization update, 2026-12-03: the owner now authorizes committing/pushing all project changes to main and running native Linux/Windows CI, including fixes and validation evidence. This supersedes the local-only restriction described below. Publishing, signing, tagging and deployment remain prohibited. Native results for the new committed source are pending; earlier evidence retains its recorded scope.

Recorded 2026-12-03 (Asia/Manila). **Milestone 8C is incomplete.** Windows enforcement, tests, workflow changes and maintainer documentation are implemented locally; native acceptance of the replacement Windows implementation has not run. No certification, legal approval, signed release or universal MCP compatibility is claimed.

## Source and authorization

Repository: [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn), default branch `main`. Base/remote revision: `566ef5243ae439108c822ee6da0838b949dc87d5`. The implementation is a dirty working-tree snapshot, not a new tested commit. Sorted code/manifest/workflow snapshot SHA-256: `4278739d535d0c25699336e52799d622316cca00352eeb20cd3737fb60a1e91b`; inventory and hashing scope are retained in `work/m8c/code-snapshot.json`. Documentation is excluded from that code digest and can be updated without inventing a new source revision.

The test-specification commit566ef52 was committed/pushed under preceding approval before the later restriction arrived. All subsequent implementation remains local, uncommitted and unpushed. The latest instruction prohibits further commits, pushes and source uploads. No repository settings, tags, signatures, public release artifacts, releases, packages or deployments were created by this local continuation. Existing history was preserved.

Current-source Linux/Windows execution cannot be claimed: the host is macOS and no usable Linux/Windows native execution environment was found locally. `docker`, `podman`, `qemu-system-x86_64` and `pwsh` were unavailable on PATH. Uploading the new source to GitHub Actions would violate the current boundary. This is a remaining acceptance blocker, not a passing test or a reason to weaken enforcement.

## Windows ACL architecture

The narrow `anvilyn-windows-security` helper uses already locked `windows-sys 0.61.2`; no additional registry package was introduced. The workspace now has nine project crates: the eight application crates still forbid unsafe code. The helper denies unsafe code except inside one documented FFI module, also denying unsafe operations in unsafe functions. No raw handles/pointers cross its safe `PrivateAudit` API.

Policy for both `.anvilyn` and `audit.jsonl`: effective `TokenUser` owner and exactly `O:<SID>D:P(A;;FA;;;<SID>)`. The DACL must be present, valid, protected and non-null, with one explicit unflagged allow ACE for that same SID and exact `FILE_ALL_ACCESS` mask. No additional SYSTEM, Administrators, Users, Everyone or inherited ACE is allowed. SYSTEM is allowed only when it is the current effective user itself. Owner full control permits owner administration; runtime file handles request generic read plus append data, without `FILE_WRITE_DATA` overwrite rights.

`OpenThreadToken` is attempted first; only `ERROR_NO_TOKEN` permits process-token fallback. All other token failures fail closed, and effective identity is rechecked before I/O. Counted/aligned token/SID buffers are validated and SDK allocations are released through `LocalFree` guards. `File`/`OwnedHandle` close handles reliably.

`NtCreateFile` creates fixed single-component names relative to retained directory handles using `FILE_CREATE`, an explicit descriptor and `OBJ_DONT_REPARSE`. This avoids a post-creation inherited-ACL interval and rejects redirects, including dangling directory links. On an existing-name collision, an inspection open uses `FILE_OPEN_REPARSE_POINT` with no creation descriptor, truncation or repair. Directory options follow the documented SDK compatibility constraints. Root/directory/file handles omit delete sharing and remain retained across storage clones.

`GetSecurityInfo`, security-descriptor control/DACL APIs, `GetAce`, SID checks and handle file information validate the actual opened object. Unexpected owner, ACE type/count/flags/mask/SID, null/unprotected ACL, reparse object, unexpected kind, non-disk object or audit hardlink causes refusal. Storage acquires its existing OS lock, then revalidates before reading records or appending. It uses a clone of the same validated file object, not a path reopen. Failed checks still release the operation lock and surface redacted storage errors.

Unsafe code is necessary because the existing safe capability API cannot pass a Windows creation security descriptor. Every unsafe block documents pointer lifetime, initialization, alignment or ownership. The helper adds no shell/PowerShell calls at runtime; PowerShell is used only for independent test observation/mutation. [Windows audit security](docs/WINDOWS_AUDIT_SECURITY.md) documents API contracts and limits.

## Tests implemented and native status

| Suite | Cases and assertions | Actual status for current code |
| --- | --- | --- |
| Windows helper: 11 tests | Protected dir/file beneath inheritable Everyone parent; owner access/append/lock/sync; broad/null/empty/inherited/additional/deny ACE refusal unchanged; wrong owner; post-open ACL tamper; pre/post-open hardlinks; retained namespace handles; directory/file symlinks; dangling symlink outside-target preservation; SDK junction fixture; invalid roots; anonymous-token API failure without process fallback | Compiled with Windows GNU/MSVC; **not executed** |
| Windows storage: 3 integration tests | Independent PowerShell owner/protection/exact-ACE state; directory/file post-open ACL changes block reads, writes and reopen without repair; post-open hardlinks block reads/writes/reopen without modifying data | Compiled; **not executed** |
| Existing portable storage/audit/runtime tests | Concurrent whole-record writers, bounded lock wait, corruption/capacity errors, restart, metadata-only redaction, no secret echo, runtime failure before returning invocation output | Passed on macOS as part of87 Rust tests; current Windows execution pending |
| Tooling: 68 tests | Existing secure archives/provenance/host gates plus Windows ACL policy mutation/malformed evidence tests, actual available-host negative audit stores,14 readiness tests, exact-read-only GitHub evidence behavior | Passed on macOS, zero skips; pure Windows policy tests do not prove OS enforcement |
| Extracted binary | Real startup/help/init/doctor/status, MCP handshake/discovery/invocation/denial/EOF, confinement, path denials, symlink rejection, metadata audit, Unix modes and insecure existing directory/file rejection unchanged | Passed on actual local macOS only |

Windows tests exercise real SDK ACL state rather than substituting mock security claims. Restricted wrong-owner/symlink fixture setup fails explicitly with `UNAVAILABLE`; it is never silently counted as passed. A runner lacking required privileges remains an unresolved fixture/acceptance limitation. No separate-account interactive access test has executed. Do not infer native Windows pass counts from the number of tests that compile.

The existing concurrent-writer test is portable and included in future Windows workspace execution. Linux-specific filesystem tests compiled through the Linux target and ran on the Unix macOS host where applicable; there is no current-source native Linux result.

## Actual commands, exits and counts

Local host: **macOS15.5 arm64**, Darwin24.5.0; Python3.9.6. Primary toolchain Rust/Cargo **1.100.1**, host `aarch64-apple-darwin`. Project wrapper `work/cargo` selects project-local Cargo/Rustup state; it invokes the listed Cargo commands. Per-command arguments, stdout/stderr logs, exits and durations are retained in the evidence paths below.

| Command | Exit | Evidence/scope |
| --- | ---: | --- |
| `cargo fmt --all -- --check` | 0 | `work/m8c/final-acceptance/format.log` |
| `cargo check --workspace --locked` | 0 | `final-acceptance/check.log` |
| `cargo check --workspace --all-targets --all-features --locked` | 0 | `final-acceptance/all-target-check.log` |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 | `final-acceptance/clippy.log` |
| `cargo test --workspace --locked` | 0 | `final-acceptance/rust-tests.log`:87 passed,0 ignored; doctests executed with0 cases |
| `cargo build --release --locked -p anvilyn-cli` | 0 | `final-acceptance/release-build.log` |
| `python3 -m unittest discover -s scripts/tests -v` | 0 | `final-tooling.log`:68 passed,0 skipped; rerun after adding new policy/governance payload docs |
| `cargo check --workspace --all-targets --all-features --locked --target x86_64-unknown-linux-gnu` | 0 | `final-checks/linux-cross-check.log`; compilation only |
| `cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-gnu -- -D warnings` | 0 | `final-checks/windows-gnu-clippy.log`; compilation/lint only |
| Same strict Clippy with `--target x86_64-pc-windows-msvc` | 0 | `final-checks/windows-msvc-clippy.log`; compilation/lint only |
| Rust1.89.0 workspace check, all-target/all-feature check and workspace tests through `ci_checks.py --profile msrv` | 0 each | `work/m8c/msrv-green/checks.json`:87 passed,0 ignored on macOS |
| `cargo +1.89.0 check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc` | 0 | `final-checks/msrv-windows-msvc-check.log`; compilation only |
| `work/release-tools/actionlint -color` | 0 | `final-checks/workflow-lint.log`; no hosted execution implied |
| `cargo-audit audit --db work/m8c/advisory-db --file Cargo.lock --no-fetch --json --deny warnings` | 0 | `audit-command.json`, `audit.json`, stderr log; exact tool/database below |
| `cargo metadata --locked --offline --format-version 1` and `check_notices.py --metadata work/m8c/metadata-final.json` | 0 each | Coverage matches158 registry packages; legal approval=false; two text gaps remain |
| `maintainer_readiness.py --repository CharlieJamesGwapo/anvilyn --root .` | **1** | `readiness-final-docs.json`: complete read-only evidence, actual blockers; not a passing readiness gate |
| `release.py package --cargo "$PWD/work/cargo" --binary target/release/anvilyn --output work/m8c/candidate` | 0 | `package.json`; local dirty candidate, no upload |
| `release.py verify <archive> --smoke --work-directory work/m8c/archive-smoke` | 0 | `candidate-checks/archive-verification.log`; bounded integrity/extraction and real binary smoke |
| `native_validation.py --candidate-directory work/m8c/candidate --expected-os macos --expected-sha256 <recorded> --expected-source-sha 566ef5243ae439108c822ee6da0838b949dc87d5 --evidence work/m8c/extracted-macos.json --allow-local` | 0 | `extracted-macos.json`; `execution_kind=local_calibration`, `native_github_execution=false` |

The final Cargo runner is `python3 work/m8c/run_final_checks.py`, exit0, with durable summary `work/m8c/final-checks/checks.json`. It calls the shared native profile with `--evidence work/m8c/final-acceptance/checks.json`. The final Python-only rerun explicitly selected `target/release/anvilyn` using `ANVILYN_RELEASE_TEST_BINARY`.

Local candidate `anvilyn-0.1.0-macos-arm64.tar.gz` SHA-256: `4eec0d0e5db0b5edac550ae2b41619eb20493dcd35901650fafcd6b835c8447e`. It records base566ef52 and `source_dirty=true`. It was packaged before final report-only edits; its payload hashes identify that exact documentation snapshot. It is a retained local development fixture, not a downloaded GitHub artifact or a release. The archive now includes the new Windows policy, maintainer readiness, governance, attribution, threat model and expansion roadmap guides.

## Hosted CI evidence: baseline only

[CI46995805571](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46995805571) tested **566ef52 before replacement implementation**. Ubuntu job143874761963 and macOS job143874762529 succeeded on that older source. [Windows job143874762359](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46995805571/job/143874762359) failed the new requirement: `audit DACL must disable inheritance`, observed `false`, expected `true`.

Actual failed runner: `windows-latest`, Windows Server2025 Datacenter10.0.26100, image `windows-2025-vs2026` version20261123.321.1, runner2.338.2, pinned1.100.1 compiler. Original log: `work/m8c/windows-baseline-566ef52.log`. This is valid red proof against inherited ACLs. No green native replacement run exists. The earlier Milestone8B successes remain preserved separately in [the native platform report](ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md), under an explicitly historical heading.

| Current implementation | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Local native execution | Unavailable | Passed with scope above | Unavailable |
| Current-source hosted CI | Not run | Not run | Not run |
| Current-source downloaded GitHub candidate | Not run | Not run | Not run |
| New Windows ACL native assertions | N/A | Excluded by target configuration | **Not run** |

## Workflow architecture and sequence

`docs/WORKFLOW_STRUCTURE.md` was updated before workflow edits. Existing responsibilities remain separate:

1. CI: pinned toolchain format/check/all-target/strict Clippy/tests/tooling on Ubuntu/macOS/Windows. Local additions introduce explicit Rust1.89 Ubuntu/Windows MSRV check/test jobs, with retained evidence.
2. Security: strict vulnerability/maintenance advisory audit, notice reconciliation and PR-only dependency review. No ignored findings or `continue-on-error` escape. Evidence does not grant legal approval.
3. Native: actual Ubuntu/Windows workspace tests, release binary packaging, immutable artifact-ID download and extracted-only execution. Windows workspace tests execute helper/storage ACL suites; extracted PowerShell observation requires exact current-user/protection/ACE policy plus insecure-store refusal.
4. Candidate preparation: exact-source CI/security/native gates before review artifacts. Human approval, publisher identity and separately authorized signing/publication remain additional gates.

Actions retain immutable SHA references and least-privilege permissions; checkout credentials are not persisted, fixtures are synthetic, and no secrets are passed to the runtime. Timeouts fail nonzero. Windows tooling's outer600-second bound accommodates multiple mandatory60-second ACL subprocesses; Unix retains180seconds. No new workflow has been uploaded/run for this source.

## MCP compatibility

The real optimized extracted macOS server passed initialization, ten exact read-only tool definitions, tool invocation, configured read denial, eleven portable path denials, outside-directory/symlink confinement, audit success/denial events, metadata-only output and clean EOF. Existing protocol tests also passed legacy/current flows, malformed/oversized messages, resources/prompts and termination behavior. JSON decoding of protocol responses and separate stderr handling enforce stdout cleanliness. These are native server/protocol tests, not a named-client model conversation.

No named client was newly accepted on this local source. Historical macOS evidence remains version/binary scoped: Codex CLI0.144.6 discovery plus direct/resource/denial checks; Claude Code2.1.293 discovery; OpenCode1.18.27 V1 discovery. Cursor, Gemini CLI, OpenCodeV2, Linux/Windows named-client integrations and broader interactive/approval flows remain unverified. See [CLIENT_VALIDATION.md](docs/CLIENT_VALIDATION.md); no universal MCP claim.

## Dependency and release security

Strict cargo-audit **0.23.0**, RustSec database **95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b**,1596 advisory records,167 locked packages: **0 vulnerabilities,0 warnings,no ignored advisories**, exit0. This is one database snapshot, not a guarantee against unknown vulnerabilities. Lockfile SHA-256: `3eaa2839a3c876854197ecb9eecba9862f17be96eab2b213dba1d9025efe7b1c`.

Inventory:167 total packages/9 workspace/158 registry; coverage matches. Existing93 raw notice blocks remain byte-identical; two verified supplements bring the distinct raw blocks to95. `r-efi6.0.0` AUTHORS permissions and `valuable0.1.1` exact-source upstream LICENSE have recorded archive/checksum/commit provenance in [LICENSE_REVIEW.md](docs/LICENSE_REVIEW.md). Remaining gaps: `winapi-i686-pc-windows-gnu0.4.0`, `winapi-x86_64-pc-windows-gnu0.4.0`. Notice SHA-256: `295568fed178c20d5b8e17e152b6a1eba833cd019718987024cab68e01683ee0`. **Human license/distribution review remains required; legal_approval=false.** Root MIT text and ownership notices were preserved. MIT OR Apache-2.0 is a roadmap proposal, not a license change.

Archive tests/verification retain traversal/link/collision/size/metadata rejection, SHA-256 sidecar/payload integrity, no-overwrite outputs and dirty-source honesty. Checksums establish byte integrity, not authenticity. No signing, provenance attestation, notarization, SBOM or independently reproduced-build claim was introduced. No credentials or production data were used as fixtures.

## Original failures and resolutions

- Native baseline Windows ACL assertion failed as above; replacement code is implemented but native resolution remains **unverified**. Do not close that native acceptance finding based on compilation.
- Windows GNU strict Clippy rejected unnecessary mutable stderr and nonconditional capability dependencies. Removed the unnecessary mutability and restricted those dependencies to non-Windows; strict GNU/MSVC checks now exit0. Original `windows-gnu-clippy.log` and fixed/final logs are retained.
- New native ACL validator tests failed before implementation; mutation/malformed evidence now rejects invalid policy. The available-host negative-store assertion initially lacked its result; actual binary fixtures now fail closed without changing data/security. Red/green logs retained as `native-acl-logic-*` and `native-permission-rejection-*`.
- Readiness tests drove read-only evidence/error handling; final14 pass. MSRV profile initially rejected `msrv` (exit2); implemented shared compile/test profile, then actual1.89 checks/tests passed. Preserve `msrv-profile-red.log` and `msrv-profile-green.log`.
- Source review added `OBJ_DONT_REPARSE` and a dangling-directory-link regression to prevent create-time redirect side effects; Windows cross-checks compile it, native execution remains pending.

Internal read-only review found no concrete Important/Critical defect in the reviewed implementation scope. It did not execute Windows tests and is not an external security audit. API contract review and cross-checks do not replace the native gate.

## Maintainer readiness and remaining blockers

The read-only GET-only readiness command exited1 with three blocker categories: GitHub private vulnerability reporting disabled; no observed effective `main` rules/legacy protection; two notice text gaps. Secret scanning and push protection were enabled; funding remains inactive. No settings were changed. Its `public_release_ready` field is always false because automated evidence never grants human approval.

Security reporting is intended to use GitHub private vulnerability reporting after administrator enablement and a benign notification test. Security responders, conduct recipient, response responsibilities, release approver and signer identities remain pending human assignment. No email, maintainer identity, response SLA, legal approval or fictional reviewer is invented. [GOVERNANCE.md](GOVERNANCE.md) is a proposed operating process requiring owner adoption; [MAINTAINERS.md](MAINTAINERS.md) records unassigned responsibilities. Funding can remain inactive.

Release blockers: current-source native Windows ACL acceptance; current-source hosted/Linux candidate checks; actual private reporting/notification ownership; branch-policy review; two notice gaps and final distribution legal review; conduct contact; publisher/signing/provenance decisions; appropriate independent assurance; intended named-client scope review. Publishing remains prohibited regardless of local check success.

## Limitations and next milestone

Retained handles prevent path substitution of opened objects, but ACL validation and I/O are not atomic. Owner/admin/SYSTEM can alter permissions between checks and already opened handles retain rights. Same-SID attackers, compromised binaries/kernels and hostile filesystem servers are outside the claim. No OS sandbox, tamper-evident log, network broker, executable plugin interface, agent delegation, secret store or human-approval protocol was added. Existing runtime dispatch remains serialized; no new performance claim is made.

Legacy inherited stores fail closed; no automatic ACL repair/history deletion/migration is supplied. Broader filesystems, remote shares, token contexts, Windows versions, other architectures and privilege-restricted fixtures require actual acceptance. Current Windows system-principal/alternate-account access behavior is not experimentally established.

Recommended next task: obtain an authorized native execution route for this exact reviewed source, execute all Windows ACL/storage/extracted-binary cases and current-source Linux/macOS checks, preserve original failures and fix legitimate defects. Do not upload source under the current restriction. Then close the human maintainer/security/notice gates. Advanced expansion remains staged P0–P4 in [ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md); do not implement all proposals at once.

## Changed files and retained evidence

New source: helper crate manifest plus `src/lib.rs`, `src/ffi.rs`, `src/ffi/tests.rs`; `scripts/maintainer_readiness.py` and its test module. Modified source: storage manifest/implementation/Windows integration tests, Cargo.lock, shared CI/native/package scripts, native-harness tests, CI/native workflows.

New documentation: this report, Open-Source Excellence Roadmap, AUTHORS, GOVERNANCE, MAINTAINERS, THIRD_PARTY_LICENSES, THREAT_MODEL, Windows audit security and maintainer-readiness guides. Updated documentation: implementation plan, tasks, changelog, README, root SECURITY, CONTRIBUTING, CODE_OF_CONDUCT, ROADMAP, notices, native report, architecture/security/install/setup/license/checklist/signing/workflow guides, development log and implementation plan under docs/superpowers/plans. The final change inventory records exact paths and statuses.

Evidence is retained locally under ignored `work/m8c/`: original Windows failure; final Cargo command summaries/logs; MSRV results; tooling log; audit tool/database/output; read-only readiness snapshots; notice source/provenance reconciliation; code snapshot; local candidate/hash and extracted-binary command results. User-facing report/roadmap copies and a bounded metadata/log-only evidence ZIP are in `outputs/`. The bundle excludes binaries, dependency/tool caches, credentials and arbitrary project fixtures. No evidence or source was uploaded by this local continuation.
