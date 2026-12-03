# ANVILYN P1.4 notice and maintainer readiness report

Date:2026-12-03 (Asia/Manila).

## Decision and source scope

**Initial native attempt FAIL on Windows tooling setup; deterministic fixture fix implemented, fresh native validation PENDING. Public-release readiness FAIL; human review PENDING.** No publication, signing, tag, deployment or security-setting change is authorized or performed. Source commits/pushes and native verification are authorized.

Started from clean main `ca2213b070a77082737828a6b1dcb09db67874cc` with origin `https://github.com/CharlieJamesGwapo/anvilyn.git`. No prior work was reset, cleaned, stashed or discarded. Rust/runtime/Windows ACL implementation, dependencies, lockfile and root MIT license are unchanged. Source revision/inventory and hosted run evidence will be added after actual execution; a configured workflow is not evidence of success.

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

Executed on macOS ARM64 with Rust1.100.1, Rust1.89.0 and Python3.9.6. The existing `work/cargo` wrapper selects the workspace-local trusted toolchain. Actual argv, logs, exits and counts are retained under ignored `work/p1-4/validation/`; curated evidence will be versioned after hosted acceptance.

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

The five notice-integrity tests, two new readiness cases, five offline source-verifier cases and one candidate-payload case were observed failing before their respective implementations, then passing. Original outputs/exits are retained in `work/p1-4/*-red.{log,json}` and corresponding green files. They cover forged references, raw CRLF, corrupt/empty/duplicate/orphan text, CLI explicit-gap failure, readiness false-green prevention, archive/license/blob tampering, traversal without extraction and required distribution payloads. Existing tests were preserved.

`git diff --check` initially found an extra appended framing blank line at EOF. Removed only the two new framing LF bytes, preserved the exact raw MIT license and all prior text, verified all95 old bodies again and reran inventory. This was artifact framing, not modified license text or a relaxed digest rule.

## Workflow architecture and native acceptance

CI retains Linux/macOS/Windows source checks plus Ubuntu/Windows Rust1.89 checks. Security retains strict current advisory audit and now-enforced notice text integrity; PR dependency review is conditional on PR events. Native downloaded-artifact verification retains actual Ubuntu/Windows checks, exact immutable artifact download, archive/payload/source checks, extracted binary/MCP/confinement/audit tests and native Windows ACL preflight/full suites. Pins/permissions/YAML and runtime security requirements are unchanged. No candidate publication workflow is requested.

Current P1.4 exact-source native/CI results: **PENDING** until actual run completion. Previous P1.3 passes remain historical, not substituted for the changed scripts/payloads. Counts and runner image/toolchain details must come from the new actual logs/evidence, including explicit Windows POSIX-only skips.

## MCP compatibility and security scope

Current local full suites execute real STDIO initialization/tool discovery/invocation, permission denials, confinement, audit/redaction and EOF/clean stdout checks. New named-client integrations were not attempted. Historical macOS scoped Codex CLI0.144.6, Claude Code2.1.293 and OpenCode1.18.27 observations remain in [client validation](docs/CLIENT_VALIDATION.md); Cursor/Gemini and broader model-driven/approval UI flows remain untested. Native protocol checks are not universal MCP compatibility.

No new runtime dependency, unsafe code, provider credential, filesystem permission grant or settings mutation was introduced. Windows protected current-user-only audit DACL guarantees/limits remain unchanged and require actual native evidence below. This is not an administrator/SYSTEM/same-SID-process isolation boundary. Checksums/prefix IDs establish technical integrity, not publisher identity. Legal/security approval is not inferred.

## Remaining release blockers and next milestone

Private reporting must be separately authorized/enabled/tested by an administrator; real responders/conduct contacts and branch policy remain pending. Human target-distribution/license review must assess the complete notice provenance and its limitation, combined/alternative expressions and non-Cargo components. Publisher/signing/provenance identity/custody, independent assurance and intended-client acceptance remain unreviewed. Funding remains optional/inactive. No administrative change or legal approval was invented.

Recommended P1.5: owner-led maintainer decisions and version-scoped intended-client acceptance before additional execution features, with separate authorization for any repository settings change. Publication, signing, tags and deployment remain separately prohibited.

## Initial hosted failure and fixture correction

At0125f0735cf2b7cf93fab46f9716d3abcf33bc57, CI47037895895 passed all five jobs; Security47037895856 passed. Native47037899949 passed Linux but **failed Windows** before candidate upload/download: all115 Windows Rust cases and13 helper preflight passed, while tooling ran90 with one setup error and five POSIX skips. `MetadataTests.setUp` ran `cargo generate-lockfile --offline` for a dependency-free synthetic package and exceeded20 seconds. The error is retained in [original Windows tooling output](docs/validation/2026-12-03/p1-4/0125f07/initial-windows-tooling-failure.log), not relabeled as a passed native Windows run. The underlying OS/startup delay was not established by captured diagnostics; no unsupported network/cache/antivirus explanation is asserted.

The source-identity fixture now supplies a fixed minimal dependency-free Cargo.lock as LF bytes and copies the repository toolchain pin, so temporary-directory metadata does not select an unrelated global default compiler. Lock generation was unrelated to the asserted Git/source integrity behavior. Real `cargo metadata --locked --offline` and all byte/mode/staged-only/transport-helper checks remain mandatory; no timeout, failure assertion or security requirement was relaxed. An additional real-metadata regression rejects accidental fixture lock generation, failed before the change and passed after it. Focused28 release tests passed; complete local and new native execution remain required. No runtime or workflow code changed for this correction.

Corrected-source local rerun:124 Rust/0 ignored,91 tooling/0 skipped, formatting/check/all-target/strict Clippy/release, Rust1.89, compile-only alternate targets and Actionlint all exit0. Fresh strict audit/source replay/notice inventory all exit0 with the same current DB95ffa3a6. No security finding or assertion was waived. New native results remain pending.
