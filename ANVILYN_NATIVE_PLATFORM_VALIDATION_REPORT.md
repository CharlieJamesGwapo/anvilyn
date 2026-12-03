# ANVILYN native platform validation — current status

> Authorization update, 2026-12-03: the owner now authorizes committing/pushing all project changes to main and running native Linux/Windows CI, including fixes and validation evidence. This supersedes the local-only restriction described below. Publishing, signing, tagging and deployment remain prohibited. Native results for the new committed source are pending; earlier evidence retains its recorded scope.

## Milestone 8C update (2026-12-03): incomplete

The local Windows implementation now creates protected current-user-only audit DACLs and revalidates retained handles before I/O. New Windows ACL/helper/storage tests compile; they have **not executed on native Windows**. Current Linux/macOS hosted CI also has not run this uncommitted source. Local macOS checks passed (87 Rust tests, 68 tooling tests), as did Linux/Windows cross-checks, strict audit and Actionlint; those are not native Windows security acceptance.

The latest instruction prohibits commits, pushes and source uploads. The earlier test-specification commit566ef52 was already pushed under prior authority; Windows CI46995805571 failed because its old audit DACL still inherited access. That red test and historical results below cannot validate the replacement. All subsequent implementation remains local/uncommitted/unpushed.

Read the [current 8C validation report](ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md) for exact local commands/results, API policy, original failures, maintainer blockers and native acceptance requirements. Two verified notice supplements reduce current notice gaps to two winapi GNU packages; private reporting and branch controls remain unresolved. No legal/security certification or publication readiness is claimed.

---

## Historical Milestone 8B evidence — unchanged scope

The following report describes only its recorded committed revision. Statements about inherited ACLs, test counts, notice gaps and untested MSRV are historical, not the current local implementation. Preserve its exact run/hash evidence.

# ANVILYN native platform validation — Milestone 8B

Verified on 2026-12-03 (Asia/Manila). Native functional and clean-source acceptance is complete for source `0a8edc056da440176b6ca9ec64971ffa237020b7`. This is execution evidence for v0.1.0 candidates, not a public release or security/legal certification. The documentation follow-up commit records these results; later acceptance runs must retain their own revision and hashes.

## 1. Linux execution results

[Linux job 143787462704](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46971551807/job/143787462704) passed on actual GitHub-hosted `ubuntu-latest`, image `ubuntu26` / `20261122.9.1`, runner `GitHub Actions 1000004162`, architecture `x86_64`. OS version: `7.0.0-1020-azure`; Python `3.14.4`; pinned Rust/Cargo 1.100.1 (`x86_64-unknown-linux-gnu`). Attempt `1`; clean source: `source_dirty=false`.

Downloaded artifact ID: `15654923009`. Archive: `anvilyn-0.1.0-linux-x86_64.tar.gz`. SHA-256: `32e4342d72d63ddae03843a6c86b9b80e6c2506ad056ea58d6257f2ae1a03815`. Availability, source/run identity, builder digest, checksum sidecar, bounded archive inventory and payload hashes were checked before extracting and executing the candidate binary.

Version `anvilyn 0.1.0`, help, no-overwrite init, configuration paths with spaces/Unicode, doctor/status, read-only inspection, context, MCP initialization/discovery/invocation, configured read denial, eleven portable path denials, outside-root confinement, symlink escape denial, audit query/redaction and clean STDIO EOF shutdown all passed. Both normal and restricted MCP sessions shut down successfully. The package smoke also excluded a synthetic sensitive-file credential from responses and audit output.

Audit permissions were measured as directory `0700` and file `0600`. The actual external-directory symlink case passed.

## 2. Windows execution results

[Windows job 143787462019](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46971551807/job/143787462019) passed on actual GitHub-hosted `windows-latest`, image `win25-vs2026` / `20261123.321.1`, runner `GitHub Actions 1000004161`, architecture `AMD64`. OS version: `2025Server`; Python `3.12.10`; pinned Rust/Cargo 1.100.1 (`x86_64-pc-windows-msvc`). Attempt `1`; clean source: `source_dirty=false`.

Downloaded artifact ID: `15656770122`. Archive: `anvilyn-0.1.0-windows-x86_64.zip`. SHA-256: `0ed972901e98450d2005904c38e181a7d5f756df69134a916c5bd5bd3b553419`. Availability, source/run identity, builder digest, checksum sidecar, bounded archive inventory and payload hashes were checked before extracting and executing the candidate binary.

Version `anvilyn 0.1.0`, help, no-overwrite init, configuration paths with spaces/Unicode, doctor/status, read-only inspection, context, MCP initialization/discovery/invocation, configured read denial, eleven portable path denials, outside-root confinement, symlink escape denial, audit query/redaction and clean STDIO EOF shutdown all passed. Both normal and restricted MCP sessions shut down successfully. The package smoke also excluded a synthetic sensitive-file credential from responses and audit output.

Actual Windows-specific checks passed for executable startup, native absolute configuration paths, spaces/Unicode, drive-relative/absolute, UNC, extended-device, reserved-name, alternate-data-stream and trailing-name rejection. Symlink creation was supported on this runner and escape denial passed. Git inspection tests passed after pinning `.git`/`.` relative to the canonical working directory; metadata/sensitive-file/helper restrictions remain enforced.

Audit ACLs were read successfully for both directory and file. Actual owner, access identities, rights and inheritance flags are preserved verbatim in `windows-execution.json`. **The application does not enforce a private Windows DACL**: `private_acl_enforced=false`. This is an observation of the hosted fixture, not equivalent to Unix private modes or proof for other accounts/machines.

## 3. Actual CI runners and command results

Durable unmodified JSON summaries are retained in `docs/validation/2026-12-03/`. Raw command logs and retained synthetic fixtures are also in the native workflow evidence artifacts (14-day artifact retention); GitHub logs have their own repository retention policy. No binaries or credentials are committed as report evidence.

| Check on native release candidate | Linux exit | Windows exit |
| --- | ---: | ---: |
| `format` | 0 | 0 |
| `check` | 0 | 0 |
| `clippy` | 0 | 0 |
| `rust-tests` | 0 | 0 |
| `release-build` | 0 | 0 |
| `release-tests` | 0 | 0 |

Commands: `cargo fmt --all -- --check`; `cargo check --workspace --locked`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo test --workspace --locked`; `cargo build --release --locked -p anvilyn-cli`; `python -m unittest discover -s scripts/tests -v`. Evidence includes their exact arguments, exits, timings and test counts. CLI commands `--help`, init, config show, doctor, status, inspect, context and audit exited 0; a second init exited 1 as expected and preserved the existing configuration. Version/startup and MCP results are in each execution record.

## 4. Test counts and workflow gates

| Platform | Rust passed / ignored | Tool tests run / skipped |
| --- | ---: | ---: |
| Linux | 87 / 0 | 51 / 0 |
| Windows | 67 / 0 | 51 / 5 |

Windows has fewer Rust tests because Unix-only cases are excluded at compile time, not silently ignored. Its five Python skips are explicitly POSIX executable/mode/proxy/lazy-fetch fixtures. Windows symlink cases did run. Cargo doctests ran and contained zero doctest cases. Standard hosted CI additionally passed on macOS (87 Rust tests and the same tool-test suite, no skips); local macOS validation also passed formatting/check/strict Clippy, 87 Rust tests, release build and the final tool-test suite.

- `.github/workflows/ci.yml`: [successful run 46971327139](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46971327139) at `0a8edc056da440176b6ca9ec64971ffa237020b7`.
- `.github/workflows/native-platforms.yml`: [successful run 46971551807](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46971551807) at `0a8edc056da440176b6ca9ec64971ffa237020b7`.
- `.github/workflows/security.yml`: [successful run 46971327014](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/46971327014) at `0a8edc056da440176b6ca9ec64971ffa237020b7`.

The actual read-only exact-revision release-gate command exited 0 after all three workflows passed. CI/security run on main pushes and PRs; native acceptance and candidate preparation are manual. Candidate preparation requires all three successful workflows at the same revision. No tag/publication/deployment job exists. PR dependency review was skipped for these main pushes by design; that PR-only action has not been exercised against a pull request. The separate release-preparation workflow was not dispatched in this task.

## 5. MCP compatibility

Native Linux/Windows tests exercised the real extracted server over STDIO: initialization, ten exact read-only tool definitions, invocation, denied requests, audit effects and EOF. That proves server/protocol behavior in the harness, not every named client or approval interface.

Historical macOS client evidence remains version/binary scoped in `docs/CLIENT_VALIDATION.md`: Codex CLI 0.144.6 connected/discovered tools and exercised resource/direct inspection/denial calls; Claude Code 2.1.293 connected/discovered; OpenCode 1.18.27 connected/discovered with V1 configuration. These observations predate the latest binary and are not Linux/Windows client acceptance. Cursor, Gemini CLI, OpenCode V2, interactive/model-driven conversations and broader approval UI behavior remain unverified. No universal MCP compatibility claim is made.

## 6. Security findings and fixes

Strict hosted `cargo-audit 0.23.0 audit --deny warnings` exited 0: **zero vulnerability advisories, zero maintenance warnings, no ignored advisories**, against RustSec revision `9f3c50ad6a9b0dd1c74c5a15e16df52c7e29604c`. Inventory: 166 total locked packages / 158 registry packages. The original unsafe-libyaml maintenance advisory was resolved by replacing its wrapper/backend with deserialize-only serde-saphyr 2.2.0, with include/evaluation features disabled. Declared Rust minimum is 1.89; the compiler actually tested here is 1.100.1, not an MSRV test.

Hosted findings were reproduced and corrected without weakening policy:

- Newer Python rejected malformed tar fixtures before verification; fixtures now write bounded raw adversarial headers.
- Windows-only strict Clippy rejected manual async syntax; platform-specific shutdown functions preserve early Unix signal registration.
- Git for Windows rejected canonical verbatim prefixes in GIT_DIR; synthetic diagnostics showed ordinary/relative paths succeed. Fixed Windows subprocess arguments remain relative to a pinned canonical root, with metadata preflight, inherited-environment exclusion and helper restrictions intact.
- Windows text-mode checksum fixtures introduced CRLF; fixtures now preserve exact LF bytes, with a strict checksum regression. Native root comparisons use filesystem identity across equivalent Windows path forms.
- Cold Windows ACL collection exceeded the generic 15-second metadata budget. Mandatory ACL observation now has a bounded 60-second budget; generic build metadata retains 15 seconds. A child-timeout test verifies termination/nonzero failure.
- GitHub artifact listing briefly lagged upload completion. Only absent exact-ID/404 listing availability is retried within a finite budget; foreign/expired/source-mismatched or unauthorized responses fail. Download uses the read-only API. Digest, extraction and execution failures are never retried into success.
- Earlier Windows execution passed but reported dirty source because checkout conversion changed raw bytes. `.gitattributes` now preserves committed bytes; real autocrlf checkout and dirty-hosted-candidate regressions pass. Hosted candidates must be clean before upload and before execution.
- Workflows explicitly install the pinned active toolchain; the prior Rustup auto-install deprecation warning is addressed.

Archive validation rejects traversal, links, duplicates/case collisions, unsupported metadata and size-budget violations. Checksums and payload hashes establish consistency, not publisher authenticity. Actions use full immutable pins, checkout retains no credentials, runtime environments exclude the short-lived artifact API token, and required checks never use continue-on-error. Initial credential-pattern inspection found no matches in project files; this is not a comprehensive secret-history or external security audit.

## 7. Known limitations

Only the recorded GitHub-hosted x86_64 Linux/Windows images were executed; other distributions, architectures, older Windows releases, long/UNC project roots, junction variants and physical devices are not established by these results. Windows EOF shutdown was tested; console Ctrl-C/Break behavior is not the Unix signal test suite. Windows ACL privacy still depends on owner-provisioned permissions. The runtime is not an OS sandbox against a malicious concurrent process under the same account.

Named client UI/model flows and the Rust 1.89 floor need separate acceptance. No release signatures, native code signing, notarization or build-provenance attestations were created. Advisory results describe one database snapshot and do not certify absence of unknown vulnerabilities.

## 8. Remaining public-release blockers and maintainer readiness

- Human license/notice review: four actual top-level notice gaps (r-efi, valuable and two winapi GNU support crates) remain documented; complete inventory coverage is not legal approval. GitHub recognizes the root MIT license, but copyright/attribution obligations still require maintainer review.
- Private vulnerability reporting was disabled at inspection; configure and test a real private route/responders and code-of-conduct contact. Secret scanning and push protection were enabled; Dependabot security updates were disabled. No rulesets or legacy main protection were configured. Verification did not change those settings.
- Decide/enforce the Windows audit ACL policy, or explicitly document the supported owner-provisioned environment before broader distribution. Independent security assurance remains outstanding.
- Review exact final distributions, version/changelog and signing/provenance identity/credential custody. Internal native candidates are verification artifacts, not public releases. Obtain explicit authorization before signing, tagging, publishing or deploying.
- Funding remains intentionally inactive with no invented Sponsors recipient. Maintainer setup, disclosure, license review, signing options and release checklist are prepared in docs; no human approval is invented.

## 9. Recommended next milestone

Milestone 8C: Windows audit DACL enforcement and maintainer release readiness, followed by broader version-scoped client acceptance (Cursor/Gemini and interactive flows). Resolve private reporting, legal/notice review and publisher identity before separately approved public release preparation. Audit recovery remains a later roadmap item.

## Appendix — project changes since the previous committed milestone

**Created (32 files):**

- `.gitattributes`
- `.github/workflows/native-platforms.yml`
- `.github/workflows/security.yml`
- `ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md`
- `docs/CLIENT_VALIDATION.md`
- `docs/LICENSE_REVIEW.md`
- `docs/MAINTAINER_SETUP.md`
- `docs/RELEASE_SIGNING.md`
- `docs/RELEASE_VALIDATION.md`
- `docs/WORKFLOW_STRUCTURE.md`
- `docs/validation/2026-12-03/gates.json`
- `docs/validation/2026-12-03/linux-build-info.json`
- `docs/validation/2026-12-03/linux-checks.json`
- `docs/validation/2026-12-03/linux-execution.json`
- `docs/validation/2026-12-03/security-audit-command.json`
- `docs/validation/2026-12-03/security-audit.json`
- `docs/validation/2026-12-03/security-notice-inventory.json`
- `docs/validation/2026-12-03/windows-build-info.json`
- `docs/validation/2026-12-03/windows-checks.json`
- `docs/validation/2026-12-03/windows-execution.json`
- `examples/clients/opencode-v1.json`
- `scripts/check_notices.py`
- `scripts/ci_checks.py`
- `scripts/native_validation.py`
- `scripts/release.py`
- `scripts/release_gate.py`
- `scripts/tests/test_artifact_availability.py`
- `scripts/tests/test_native_validation.py`
- `scripts/tests/test_notice_inventory.py`
- `scripts/tests/test_release.py`
- `scripts/tests/test_workflow_checks.py`
- `scripts/wait_for_artifact.py`

**Modified (21 files):**

- `.github/workflows/ci.yml`
- `.github/workflows/release.yml`
- `.gitignore`
- `CHANGELOG.md`
- `Cargo.lock`
- `Cargo.toml`
- `IMPLEMENTATION_PLAN.md`
- `README.md`
- `SECURITY.md`
- `TASKS.md`
- `THIRD_PARTY_NOTICES.txt`
- `crates/anvilyn-cli/src/main.rs`
- `crates/anvilyn-context/src/git.rs`
- `crates/anvilyn-context/tests/context.rs`
- `crates/anvilyn-skills/Cargo.toml`
- `crates/anvilyn-skills/src/discovery.rs`
- `crates/anvilyn-skills/tests/skills.rs`
- `docs/AGENT_INTEGRATION.md`
- `docs/DEVELOPMENT_LOG.md`
- `docs/INSTALLATION.md`
- `docs/RELEASE_CHECKLIST.md`
