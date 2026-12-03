# ANVILYN P1.4 notice and maintainer readiness report

Date:2026-12-03 (Asia/Manila).

## Decision and source scope

**PASS — P1.4 engineering and native acceptance at `644f157b0b82d84efd4a54393bc77c88c9f1ffef`. Public-release readiness FAIL; human review PENDING.** No publication, signing, tag, deployment or security-setting change is authorized or performed. Source commits/pushes and native verification are authorized.

Started from clean main `ca2213b070a77082737828a6b1dcb09db67874cc` with origin `https://github.com/CharlieJamesGwapo/anvilyn.git`. No prior work was reset, cleaned, stashed or discarded. Rust/runtime/Windows ACL implementation, dependencies, lockfile and root MIT license are unchanged. Accepted implementation: `644f157b0b82d84efd4a54393bc77c88c9f1ffef`, Git tree `b66419965ad2534557823b09f317152f9659d3b1`. Clean source inventory aggregate `c3ca7db47686a00293b60599c8040d10cf97d366bc166794bd1557b36d6c7991`; code/examples digest `57975e8bbb3457686ead2e046105338bc5cf6794ff51912a1781f9edd88635b5`. [Per-file inventory](docs/validation/2026-12-03/p1-4/644f157/source-inventory.json) uses sorted path/type/Git-mode/size/SHA256 records, SHA256 of canonical JSON records, and excludes ignored work/outputs. No new runtime behavior or dependency was introduced. This report/evidence follow-up changes no product code; final-main verification is recorded independently in the delivered report and GitHub runs.

## Implemented

- Closed the two technical winapi GNU0.4.0 notice-text gaps. Published archives match Cargo.lock checksums. All1390 i686 and1419 x86_64 original members match pinned winapi-rs9497609; Cargo-generated normalized manifests are separately identity-checked. All95 previous raw notice bodies remain byte-for-byte, including CRLF. Apache text independently matches an existing block; one verbatim upstream MIT block is appended, giving96 blocks for158 registry package/version pairs.
- Added raw upstream license files, full-SHA256 provenance and per-member fingerprints under `docs/third-party/winapi-gnu-0.4.0/`. Candidate archives require those four files and the new maintainer decision worksheet, using existing bounded packager/hash verification. No binary archive member was executed or extracted during provenance research.
- Strengthened the shared notice gate against forged/dangling/malformed references, empty/tampered/duplicate/orphan blocks and package mismatch. Raw newline bytes are retained. CLI now exits1 for explicit text gaps as well as invalid inventory; no ignore/approval override exists. Technical summary exposes completeness/integrity and always-false legal approval.
- Added bounded offline archive/tree/source replay tool, fourteen additional tooling tests (91 total after the fixture regression), and readiness integrity evidence. The maintainer checker remains GET-only and always reports `public_release_ready:false`; human review cannot be inferred from green CI.
- Added `docs/MAINTAINER_DECISIONS.md` with evidence requirements for reporting, accountable people, governance, distribution licenses, publisher identity, independent assurance, intended clients and optional inactive funding. Updated license/setup/readiness/checklist/security/workflow docs, TASKS, IMPLEMENTATION_PLAN and CHANGELOG without inventing contacts or approval.

## Notice provenance and limitation

[License review](docs/LICENSE_REVIEW.md) and [provenance](docs/third-party/winapi-gnu-0.4.0/provenance.json) contain exact source/archive hashes. Primary upstream files: [Apache](https://github.com/retep998/winapi-rs/blob/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa/LICENSE-APACHE), [MIT](https://github.com/retep998/winapi-rs/blob/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa/LICENSE-MIT). Later [upstream packaging fix](https://github.com/retep998/winapi-rs/commit/fa4e2c5a6dc495c71e6031bdde2e52870ebf6fdf) corroborates missing license packaging, but its later copyright text was not substituted. The earlierce77bee candidate was rejected for actual manifest/member mismatches.

**Source equivalence is not unique publishing-checkout identification.** The pinned2018-02-05 snapshot postdates the2018-01-18 publications; the archives contain no VCS identity. Every original member matches, including import libraries, but the publisher's unique checkout is not known. Technical collection is complete; legal/distribution approval, license-option selection, ownership and authenticity assurance remain human work. No universal license clearance or publisher signature is claimed. The conservative full inventory includes dev/platform dependencies and is not a per-binary SBOM.

## Local checks and actual exits

Executed on macOS ARM64 with Rust1.100.1, Rust1.89.0 and Python3.9.6. The existing `work/cargo` wrapper selects the workspace-local trusted toolchain. Actual argv, logs, exits and counts are retained under ignored `work/p1-4/validation/`; curated evidence is versioned under docs/validation/2026-12-03/p1-4/644f157/.

| Actual command (cargo denotes that wrapper) | Exit/result |
| --- | --- |
| cargo fmt --all -- --check |0 |
| cargo check --workspace --locked |0 |
| cargo check --workspace --all-targets --all-features --locked |0 |
| cargo clippy --workspace --all-targets --all-features --locked -- -D warnings |0 |
| cargo test --workspace --locked |0;124 passed,0 ignored; doctests0 |
| cargo build --release --locked -p anvilyn-cli |0 |
| python3 -m unittest discover -s scripts/tests -v |0;91 tests,0 skipped (after fixture correction) |
| cargo +1.89.0 check --workspace --all-targets --all-features --locked |0 |
| cargo +1.89.0 test --workspace --locked |0;124 passed,0 ignored |
| Linux GNU all-target/all-feature check |0; compilation only |
| Windows MSVC strict all-target/all-feature Clippy |0; compilation only |
| Windows GNU all-target/all-feature check; MSRV Windows MSVC check |0; compilation only |
| work/release-tools/actionlint -color |0 |
| scripts/check_notices.py --metadata work/p1-4/validation/metadata.json |0;158 packages,96 blocks,0 gaps,integrity true,legal approval false |
| scripts/verify_winapi_notice_sources.py with actual cached crates and pinned tree |0;1390/1419 originals matched,raw licenses verified |
| cargo-audit0.23.0 audit --db fresh-db --file Cargo.lock --no-fetch --json --deny warnings |0;0 advisories,0 warnings,0 ignores |
| scripts/maintainer_readiness.py --repository CharlieJamesGwapo/anvilyn --root . |1; only private_reporting and branch_controls technical blockers |

The advisory database was freshly cloned at `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b` (1596 advisories;167 lockfile packages). No finding or maintenance warning was suppressed. The read-only readiness observation reports secret scanning/push protection enabled, private reporting disabled, no main protection/effective rules, inactive funding and zero notice gaps. All seven manual reviews remain unreviewed; the script cannot grant public-release approval.

## Regression evidence and failure handling

The five notice-integrity tests, two new readiness cases, five offline source-verifier cases, one candidate-payload case and one deterministic metadata fixture case were observed failing before their respective implementations, then passing. Original outputs/exits are retained in `work/p1-4/*-red.{log,json}` and corresponding green files. They cover forged references, raw CRLF, corrupt/empty/duplicate/orphan text, CLI explicit-gap failure, readiness false-green prevention, archive/license/blob tampering, traversal without extraction and required distribution payloads. Existing tests were preserved.

`git diff --check` initially found an extra appended framing blank line at EOF. Removed only the two new framing LF bytes, preserved the exact raw MIT license and all prior text, verified all95 old bodies again and reran inventory. This was artifact framing, not modified license text or a relaxed digest rule.

## Workflow architecture and native acceptance

CI retains Linux/macOS/Windows source checks plus Ubuntu/Windows Rust1.89 checks. Security retains strict current advisory audit and now-enforced notice text integrity; PR dependency review is conditional on PR events. Native downloaded-artifact verification retains actual Ubuntu/Windows checks, exact immutable artifact download, archive/payload/source checks, extracted binary/MCP/confinement/audit tests and native Windows ACL preflight/full suites. Pins/permissions/YAML and runtime security requirements are unchanged. No candidate publication workflow is requested.

Actual exact-source workflows (all completed/success):

- [CI 47039767291](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47039767291), source `644f157b0b82d84efd4a54393bc77c88c9f1ffef`.
- [Security 47039767263](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47039767263), source `644f157b0b82d84efd4a54393bc77c88c9f1ffef`.
- [Native downloaded-artifact verification 47039768850](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47039768850), source `644f157b0b82d84efd4a54393bc77c88c9f1ffef`.

| Platform | Actual image/version/architecture | Rust passed/ignored | Tooling run/passed/skipped | Result |
| --- | --- | --- | --- | --- |
| linux | ubuntu26 / 20261122.9.1 / X64 | 123 / 0 | 91 / 91 / 0 | PASS |
| windows | win25-vs2026 / 20261123.321.1 / X64 | 115 / 0 | 91 / 86 / 5 | PASS |

Native Rust installation logs: 1.100.1 (20ddd0171 2026-11-25); actual compiler/toolchain and command evidence retained. CI job counts and image observations:

- Rust 1.89 minimum (ubuntu-latest): 123 Rust / 0 ignored; image {'image': 'ubuntu-26', 'version': '20261129.15.1'}; all commands exit0.
- Native checks (windows-latest): 115 Rust / 0 ignored;91 tooling /5 skipped; image {'image': 'windows-2025-vs2026', 'version': '20261123.321.1'}; all commands exit0.
- Native checks (ubuntu-latest): 123 Rust / 0 ignored;91 tooling /0 skipped; image {'image': 'ubuntu-26', 'version': '20261122.9.1'}; all commands exit0.
- Native checks (macos-latest): 124 Rust / 0 ignored;91 tooling /0 skipped; image {'image': 'macos-26-arm64', 'version': '20261123.0526.1'}; all commands exit0.
- Rust 1.89 minimum (windows-latest): 115 Rust / 0 ignored; image {'image': 'windows-2025-vs2026', 'version': '20261123.321.1'}; all commands exit0.

Counts are per invocation, not summed across reruns. Windows has five explicit POSIX-only tooling skips (mode provenance, local executable selection, command proxy, symlink command proxy and lazy-fetch transport-helper fixture); new notice/source/readiness tests execute. Native Windows helper13 preflight and storage ACL3 passed; they are included/repeated in the115 workspace cases, not added to the total. No administrator-only/multi-account guarantees are inferred. Doctest invocations report zero cases.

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

| Platform | Artifact ID | Archive SHA256 | Extracted binary SHA256 |
| --- | --- | --- | --- |
| linux | 15687812540 | `fd52fb369d02edeb2ffd660d1e43a562cc32b6ff7117fbebbec7478156ee7198` | `ccaf3d225d8ffb9212ec376d0b26c59306fa11472ab6f9f0a974e2acc11a55d7` |
| windows | 15687923953 | `f5b8ab6134436028350c043df163e1521e3857964a7a7dc8a3a85a0ffb3f2624` | `d45df4c7c5f4917b02cc698597676089e7afed228fd7f1c712c0eae303d9ee44` |

Both candidates report source_dirty=false and the exact accepted revision. Download/ZIP/builder/sidecar/payload integrity passed before extraction; only the extracted binary was executed. All five new provenance/worksheet files and collected notices independently match their committed source SHA256 in each actual candidate. Native version/help/config no-overwrite, Unicode/space paths, runtime start/shutdown, STDIO initialization/discovery/inspection/denials/confinement/redaction/audit/EOF passed. Symlink observations are recorded below for each actual host. The initial Windows tooling setup failure below was fixed; the corrected-source round passed. No security test, gate or finding was relaxed.

linux symlink observation: {"external_directory_denied": true, "status": "passed"}; limitations: [].

windows symlink observation: {"external_directory_denied": true, "status": "passed"}; limitations: ["Does not isolate administrators, SYSTEM or malicious processes with the same SID; existing insecure stores are rejected, not repaired"].

Windows directory/file audit descriptors are protected, owner=current SID, exactly one explicit current-user Allow FullControl ACE (mask2032127), no inherited/extra principals or inheritance/propagation. Insecure existing directory/file fixtures were rejected with unchanged bytes/security. Path drive/UNC/device/ADS/traversal denials passed. Linux observed0700/0600. Actual ACL and runner details: [execution evidence](docs/validation/2026-12-03/p1-4/644f157/windows-execution.json).

Hosted strict security audit: cargo-audit 0.23.0, DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`, exit0;0 advisories,0 warnings,0 ignores. Hosted notice inventory confirms158/96/0 gaps with integritytrue and legal approvalfalse. Conditional PR-only review was skipped on push; strict audit actually ran. `release_gate.py --repository CharlieJamesGwapo/anvilyn --sha 644f157b0b82d84efd4a54393bc77c88c9f1ffef` exited0 (read-only engineering gates, no publication). [Full acceptance/argv/evidence](docs/validation/2026-12-03/p1-4/644f157/acceptance-summary.json).

## MCP compatibility and security scope

Current local and native hosted full suites execute real STDIO initialization/tool discovery/invocation, permission denials, confinement, audit/redaction and EOF/clean stdout checks. New named-client integrations were not attempted. Historical macOS scoped Codex CLI0.144.6, Claude Code2.1.293 and OpenCode1.18.27 observations remain in [client validation](docs/CLIENT_VALIDATION.md); Cursor/Gemini and broader model-driven/approval UI flows remain untested. Native protocol checks are not universal MCP compatibility.

No new runtime dependency, unsafe code, provider credential, filesystem permission grant or settings mutation was introduced. Windows protected current-user-only audit DACL guarantees/limits remain unchanged and are evidenced above. This is not an administrator/SYSTEM/same-SID-process isolation boundary. Checksums/prefix IDs establish technical integrity, not publisher identity. Legal/security approval is not inferred.

## Remaining release blockers and next milestone

Private reporting must be separately authorized/enabled/tested by an administrator; real responders/conduct contacts and branch policy remain pending. Human target-distribution/license review must assess the complete notice provenance and its limitation, combined/alternative expressions and non-Cargo components. Publisher/signing/provenance identity/custody, independent assurance and intended-client acceptance remain unreviewed. Funding remains optional/inactive. No administrative change or legal approval was invented.

Recommended P1.5: owner-led maintainer decisions and version-scoped intended-client acceptance before additional execution features, with separate authorization for any repository settings change. Publication, signing, tags and deployment remain separately prohibited.

## Initial hosted failure and fixture correction

At0125f0735cf2b7cf93fab46f9716d3abcf33bc57, CI47037895895 passed all five jobs; Security47037895856 passed. Native47037899949 passed Linux but **failed Windows** before candidate upload/download: all115 Windows Rust cases and13 helper preflight passed, while tooling ran90 with one setup error and five POSIX skips. `MetadataTests.setUp` ran `cargo generate-lockfile --offline` for a dependency-free synthetic package and exceeded20 seconds. The error is retained in [original Windows tooling output](docs/validation/2026-12-03/p1-4/0125f07/initial-windows-tooling-failure.log), not relabeled as a passed native Windows run. The underlying OS/startup delay was not established by captured diagnostics; no unsupported network/cache/antivirus explanation is asserted.

The source-identity fixture now supplies a fixed minimal dependency-free Cargo.lock as LF bytes and copies the repository toolchain pin, so temporary-directory metadata does not select an unrelated global default compiler. Lock generation was unrelated to the asserted Git/source integrity behavior. Real `cargo metadata --locked --offline` and all byte/mode/staged-only/transport-helper checks remain mandatory; no timeout, failure assertion or security requirement was relaxed. An additional real-metadata regression rejects accidental fixture lock generation, failed before the change and passed after it. Focused28 release tests passed; the corrected complete local and native reruns subsequently passed at the accepted revision above. No runtime or workflow code changed for this correction.

Corrected-source local rerun:124 Rust/0 ignored,91 tooling/0 skipped, formatting/check/all-target/strict Clippy/release, Rust1.89, compile-only alternate targets and Actionlint all exit0. Fresh strict audit/source replay/notice inventory all exit0 with the same current DB95ffa3a6. No security finding or assertion was waived. Corrected-source native acceptance subsequently passed at the revision above.
