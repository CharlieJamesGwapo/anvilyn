# GitHub Actions architecture

> Current P1.3 authorization, 2026-12-03: commit/push all ANVILYN source changes to main, run native Linux/Windows CI, fix failures and update acceptance evidence. This supersedes the earlier local-only/source-upload restriction. Publishing, signing, tags, deployment and security-setting changes remain prohibited. CI candidate/evidence artifacts are validation only, not public releases. Implementationc38cb76 passed CI47024987582, Security47024987438 and native47024990462; report/evidence follow-up verification remains source-scoped.

This is the authoritative workflow map for ANVILYN. It separates source checks, native artifact execution, dependency security and candidate release preparation. A passing compile check is never described as native execution. CI artifacts are test evidence/candidates, not a published release.

## Workflow organization

| File | Purpose | Triggers |
| --- | --- | --- |
| `.github/workflows/ci.yml` | Rust formatting, workspace check, strict Clippy, unit/integration/doc tests and release-tool tests | Push to `main`, pull requests, manual |
| `.github/workflows/native-platforms.yml` | Real Ubuntu/Windows Cargo checks, release build, artifact upload/download, extracted executable and MCP validation | Manual; required release acceptance |
| `.github/workflows/security.yml` | Strict RustSec lockfile audit, notice-inventory consistency and PR dependency vulnerability review | Push to `main`, pull requests, scheduled, manual |
| `.github/workflows/release.yml` | Build and validate candidate archives after source/native/security checks on the same revision | Manual; no publication or tag trigger |

`scripts/ci_checks.py` is the shared command runner for standard, native and candidate checks. `scripts/release.py` packages/verifies candidates, and `scripts/native_validation.py` exercises only the binary extracted from the downloaded archive. Shared command lists avoid drifting copies of validation logic across workflows. Workflow changes are linted locally with Actionlint before pushing.

This architecture is implemented. Completion claims and actual run links belong in `TASKS.md` and the native validation report; the existence of a workflow is not proof that it ran.

## Execution order and checks

1. **CI:** explicitly install the active toolchain from `rust-toolchain.toml` with rustfmt/Clippy (without rustup self-update), then record `rustup show`; `cargo fmt --all -- --check`; `cargo check --workspace --locked`; strict all-target/all-feature Clippy; `cargo test --workspace --locked` (unit, integration and doctests); a native CLI build; Python release/native-harness tests. Doctest counts may be zero and are reported as such.
2. **Security:** use a pinned `cargo-audit` release with a locked tool build. Fetch the public RustSec database into the job's temporary workspace, record its actual revision, and run `--deny warnings`. The job fails on advisories or denied maintenance warnings; no finding is ignored to obtain green results. Notice inventory checks establish package/version coverage, not license approval. PR dependency review evaluates changes against the base revision and is separately scoped to PR events.
3. **Native acceptance:** run on actual `ubuntu-latest` and `windows-latest` virtual machines. Build the release executable and archive; upload the pair; download that exact immutable artifact ID into a fresh directory. Wait for the exact artifact ID to become visible through the authenticated read-only API (at most 15 visibility requests; only an absent exact ID/404 is retried), using the same per-run listing as the downloader, then download it through the same API. Compare the builder digest, checksum sidecar, payload hashes and source SHA before extraction/execution. Capture actual runner OS/architecture/image, run/attempt/job IDs, commands, exit codes and test counts.
4. **Candidate preparation:** require successful CI, security and native acceptance for the requested source revision before preparing candidate artifacts. Validate the version/changelog, build/package and run extracted-binary checks. Candidates remain workflow artifacts for review. Human publication approval, signing decisions and maintainer readiness are separate gates.

A failed step returns nonzero; dependent preparation does not silently continue. Evidence collection can use `if: always()` to retain diagnostics, but it cannot turn a failing job into a passing one. No workflow uses `continue-on-error` for required security or execution checks.

## Linux and Windows execution

The native harness requires matching OS and GitHub-hosted run metadata. `--allow-local` is calibration only and always records `native_github_execution=false`, even when CI-like variables are present. Unit tests of metadata parsing do not constitute runner execution.

Both platforms exercise version/help, no-overwrite configuration initialization, absolute configuration paths containing spaces/Unicode, doctor/status, read-only inspection, MCP STDIO initialization/discovery/invocation, configured read denial, existing outside-root denial, portable path rejection, audit query/redaction and EOF shutdown. The ten expected tools must advertise read-only behavior; count alone is insufficient.

Windows cases include drive-relative/absolute, UNC, extended device, reserved device, alternate-data-stream and trailing-name forms. Symlink escape is tested when creation is permitted; unsupported creation is an explicit skipped observation with an OS error code. Historical Milestone 8B observed inherited Windows ACLs. The local 8C harness now requires the exact protected current-user-only descriptor and negative insecure-store cases; it cannot pass by merely collecting ACL output. Historical 8C enforcement/ACL execution passed at its recorded source; P1.1/P1.2 source subsequently passed native Windows atc38cb76. Do not reuse the older run as execution evidence for these local changes. Linux verifies actual audit directory/file modes `0700`/`0600`. Actual run outcomes and runner-specific limitations are recorded in the native validation report. Windows Git subprocesses use fixed `.git` and `.` paths relative to the pinned working directory, because Git rejects Rust canonical verbatim prefixes in `GIT_DIR`; the canonical policy root and metadata validation remain unchanged.

MCP protocol and server behavior checks are distinct from named client integration. Existing macOS Codex/Claude/OpenCode results remain version-scoped; they do not prove those clients on Linux/Windows, Cursor/Gemini, approval UIs or model-driven conversations.

## Triggers, branches and required checks

Standard validation and security run for `main` pushes and pull requests. Native acceptance is manually dispatched on a selected revision; it must complete successfully for release preparation. No release/tag creation or publication is triggered by a push or tag.

Before merging, maintainers should require successful CI and security audit; PR dependency review applies on PRs. Before release, also require native Ubuntu/Windows execution for the exact source SHA, version/changelog and notice review, and candidate verification. These are documented requirements. Repository branch protection/rulesets are not asserted to be configured unless separately verified and authorized.

The source revision checked out is the event revision; artifact metadata and execution evidence are bound to that SHA. A dirty working tree is reported explicitly. Hosted native acceptance rejects dirty candidates; `.gitattributes` disables automatic text conversion to preserve raw committed bytes across Windows/Unix checkouts. Local calibration can still record a dirty source snapshot without claiming hosted acceptance. Checksums establish integrity rather than publisher identity. Image labels such as `ubuntu-latest` can move; actual image versions are recorded instead of inventing a fixed image.

## Permissions and untrusted contributions

- Default workflow permission is `contents: read`; native acceptance additionally needs `actions: read` for exact-ID artifact availability/download. no repository write, release write, deployment or signing permission is needed for source/native/security checks.
- Official actions are pinned to immutable full commit SHAs with version comments. Updates require reviewing upstream changes, compatibility and pins together.
- Checkout uses `persist-credentials: false`. The built-in short-lived job token is scoped only to artifact API steps; no provider keys, personal tokens or repository secrets are forwarded to tested binaries. Runtime subprocess environments are explicit allowlists; fixtures contain only synthetic data.
- Pull requests run through `pull_request`, never privileged `pull_request_target` executing untrusted code. No signing keys or publication credentials are used by PR jobs.
- Compiled targets and executables are not shared in a writable cross-trust cache. Initial workflows intentionally trade build time for a small trust surface. A future cache must be keyed by OS/toolchain/lockfile and must not let untrusted PR state poison trusted main/release builds.
- Candidate and evidence artifact names include platform/run/attempt; existing artifact IDs are not overwritten. Downloads use the exact uploaded ID rather than an ambiguous “latest” artifact.
- Archive validation rejects traversal, links/reparse inputs, duplicate/case-colliding names, unsupported metadata/compression and size-budget violations before executable invocation. Generated fixtures/partial results are retained for explicit owner handling.

## Dependency review and updates

The lockfile is committed; application builds use `--locked`. Dependencies must remain compatible with the declared Rust floor and the pinned build toolchain. The YAML parser's unmaintained native backend was replaced with deserialize-only `serde-saphyr 2.2.0`; filesystem include/evaluation features are disabled. This requires a Rust 1.89 minimum, while the pinned tested toolchain remains 1.100.1. The fresh strict audit has no advisories or warnings at its recorded database revision.

Updates should be focused changes with lockfile, notices, parser/security tests and target checks reviewed together. PR vulnerability review and RustSec auditing complement each other; neither establishes absence of unknown vulnerabilities or legal approval. Advisory-database/tool versions are captured so a result can be interpreted at its actual scan time. New advisories must be resolved or explicitly reviewed as remaining blockers, never hidden through a blanket ignore.

## Release authorization boundary

Intended sequence: CI passes → native platform checks pass → security checks pass → version/changelog verified → candidate artifacts built → checksums/payloads/execution verified → maintainer review/approval → separately authorized signing/publication.

Earlier instructions authorized source commits/pushes and CI artifacts. That temporary restriction has been superseded by explicit approval for source pushes and native CI. Public releases, package publication, production deployment and signing remain prohibited. No workflow implements those actions. See `MAINTAINER_SETUP.md`, `RELEASE_SIGNING.md`, `LICENSE_REVIEW.md` and `RELEASE_CHECKLIST.md` for remaining human decisions.

## Milestone 8C workflow changes and authorization history

The current continuation adds native Windows audit enforcement tests to the source/native suites and strengthens extracted-binary ACL acceptance. Architecture must remain CI (three platforms), strict Security, and native downloaded-artifact Ubuntu/Windows acceptance, with immutable action pins and read-only permissions. No required failure may be hidden. Evidence must distinguish test-specification baseline566ef52 from the uncommitted implementation.

The initial 8C continuation prohibited commits, pushes and source upload. The owner subsequently authorized all source pushes to main and native CI/fixes. The earlier test-specification commit566ef52 was pushed under the preceding authorization before this boundary arrived. Existing hosted runs can establish that baseline test fails; they cannot establish success for the new local implementation. Native current-source acceptance remains incomplete unless that exact source can be executed in an authorized native environment. No repository settings, contacts, signing or publication are changed.

The local8C workflow update also adds an explicit Rust1.89 MSRV check/test matrix (Ubuntu and Windows) through the shared check runner. The normal profile retains formatting, full checks, strict Clippy and executable/tool tests on the pinned toolchain. All profiles compile all targets/features with --locked. Native Windows workspace tests include the dedicated security-helper and storage ACL suites; extracted-binary acceptance independently requires protected owner-only ACLs and unchanged insecure fixtures. Maintainer readiness remains an owner-invoked read-only snapshot, not a green CI substitute for unresolved contacts/legal/settings decisions. The workflow changes have been pushed; actual exact-revision outcomes are recorded in the 8C report.

The Windows available-host tooling integration test has a bounded 600-second outer budget to accommodate its multiple mandatory 60-second ACL subprocesses; Unix retains 180 seconds. Individual required checks still fail on timeout. This is a timeout budget, not execution evidence.


### Native artifact endpoint regression (c34a58e)

The exact candidate appeared in the per-run listing, but the archive download endpoint still returned404. Listing visibility does not imply content readiness. The native workflow will use a small standard-library/installed-gh downloader that retries only explicit HTTP404 responses (at most five requests, two-second gaps,45-second request/output bounds), then validates the upload ZIP digest, bounded flat two-file inventory, builder candidate digest and exact checksum bytes before creating the fresh destination. Authentication/network/integrity/execution failures are not retried. Existing exact-ID/run/SHA metadata checks remain required. Download bodies/diagnostics stay outside uploaded evidence; only sanitized attempt/hash metadata is retained.


Native Windows runs a fast security-helper preflight immediately after toolchain setup, before the full workspace suite. Its separate durable summary reports the13 helper tests; the full workspace reruns them as part of its complete count. Do not add preflight and workspace counts as distinct tests. This surfaces SDK/ACL fixture failures before slower PowerShell and extracted-binary cases; it does not replace any required check.

## Final Milestone8C and selected DX acceptance

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Native Windows helper13/storage3 and downloaded-binary enforcement passed; no ACL requirement was relaxed. Full counts91 Unix/87 Windows Rust and77 tooling, with five Windows POSIX-only skips. Policy inspector/explainer, tested examples and measured local baseline are included. All original failures remain recorded; contacts/legal/settings/authenticity gates remain pending. No release/signing/tag/deployment.

## P1.3 exact-source acceptance

Capture the dirty checkout as a sorted path/type/Git-mode/size/SHA256 inventory before testing, preserve prior work and compare the code/examples digest again afterward. HEAD alone cannot identify uncommitted implementation. Standard Cargo/MSRV/tooling and local extracted-binary checks run on the actual host; foreign-target Cargo checks remain compile-only. Following explicit owner authorization, current Linux/Windows execution, Windows-only missing-Git/ACL cases and hosted downloaded-binary verification passed atc38cb76. The earlier BLOCKED checkpoint remains archived. No workflow is dispatched against old main to imply new-source acceptance.

If a native route is separately authorized, execute the exact reviewed source on actual Linux/Windows, retain runner/image/Rust/argv/exits/counts, run Doctor/simulation/security/ACL and downloaded-binary checks, and bind artifacts to that identity. Existing workflows are not modified or enabled by this local continuation. Record untested symlink/privilege cases explicitly, never as passed or silently ignored. Required P1.3 local evidence and matrices: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. Those native gates passed at the recorded implementation revision; human public-release gates remain open.

## P1.4 notice integrity and readiness

Workflow responsibilities, immutable pins and least privileges remain unchanged. Security already invokes `scripts/check_notices.py`; it now fails on explicit missing text or invalid/dangling/corrupt/duplicate/orphan text references as well as dependency coverage mismatch. No continue-on-error or ignore switch was added. CI/native tooling suites execute notice, source-verifier and readiness regressions on real platform Python; no additional network or build dependency is required. The owner-invoked source verifier is offline and uses separately fetched pinned upstream evidence; tests use bounded synthetic archives, while the actual0.4.0 archives were independently compared locally. The GET-only maintainer snapshot exposes technical notice completeness and requires a pending human decision worksheet; it never configures controls or approves a release. Current results: ../ANVILYN_P1_4_MAINTAINER_READINESS_REPORT.md.

P1.4 initial native47037899949 failed Windows tooling setup after Rust/ACL success: unnecessary synthetic Cargo lock generation exceeded20sec. Retained original failure. The corrected fixture uses exact dependency-free LF lock bytes and the repository toolchain pin; real locked/offline Cargo metadata and every Git/source-integrity assertion remain. No timeout, retry or security waiver added. Corrected-source native execution must pass before acceptance.

P1.4 implementation644f157 passed CI47039767291, Security47039767263 and native47039768850. Native Linux/Windows each executed91 tooling tests (Windows5 explicit POSIX skips),123/115 Rust, actual downloaded binaries and Windows ACL enforcement. Zero technical notice gaps; administrative/human release gates remain unresolved. Final evidence/provenance-documentation main is checked separately.

## P1.5 client verification and maintainer handoff

Workflow responsibilities/pins/permissions remain unchanged. Shared tooling discovery runs the verification-only client_protocol observer tests, including actual host-binary STDIO forwarding and output-failure cleanup, on Linux/macOS/Windows. Installed named-client probes are owner-run macOS experiments with calibrated OS network/personal-data denial and isolated configuration; no client installer, login, credential or provider request is added to CI. Native server/proxy execution does not claim named-client execution. Current source/client/native evidence belongs in ANVILYN_P1_5_CLIENT_MAINTAINER_ACCEPTANCE_REPORT.md. Human/admin release gates remain separate.

P1.5 actual Codex transport correction uses independent exclusive log files per transport, not shared append/overwrite. Shared source/native tooling tests exercise the multi-transport relay against real host binaries; installed clients remain separate owner-run evidence. CLI/SDK teardown that omits a relay closing record remains explicitly unverified even when health exits0.

P1.5 corrected implementationc0388d9 passed CI47050670433, Security47050670709, native47050706003. Shared native profiles executed104 tooling cases (Windows5 POSIX skips) and actual downloaded binaries/ACL checks. Named-client macOS evidence remains separately scoped and PARTIAL; no workflow installs clients or makes model requests. Final report/evidence-only main is independently checked.

## P1.6 guided onboarding checks

The existing CI/shared source checks execute Rust preview/onboarding integration tests and the real project-understanding MCP fixture. Native downloaded-artifact verification additionally executes all six client preview schemas before runtime startup in that synthetic project, comparing the retained synthetic project's bytes/entries after every preview, then checks actual onboard diagnostics/decisions/lifecycle and config preservation. Python regressions prove mutation rejection; the exact new guide/fixture files are required candidate payloads within the existing64-member archive bound. No action references, workflow privileges, provider/client credentials or release authority change. Named-client P1.5 observations remain historical; schema preview and native server testing do not certify those clients.

Native preview acceptance verifies absolute executable/config file identity and config parent identity, allowing Windows extended-length spelling while rejecting hardlinked configs under different roots. Onboard acceptance inspects its actual ordered success startup/shutdown audit records before any later command and compares all ten default-fixture grants. Python3.11+ parses the actual native Codex TOML; local Python3.9/3.10 explicitly records unavailable syntax validation while retaining source Rust roundtrip evidence, rather than treating nonempty text as a syntax pass.

The final P1.6 tooling suite includes32paired real-binary pipe/file help rounds (64invocations), using the CI debug binary or native candidate release binary as explicitly selected. Compare complete output and command presence; retain hashes and bounded failure output. This investigates the original Windows incomplete-help observation without relabeling it fixed or suppressing acceptance failures.

## P1.7 task-context native acceptance

The existing source/native/MSRV jobs run policy bounded-I/O, planner/receipt and real CLI tests; no new MCP capability or workflow permission is added. Native downloaded candidates must execute task context planning, independent sanitized-source/excerpt/root hash checks, fresh/changed/missing/current-policy-denied/traversal/root-mismatch verification, metadata audit redaction and project/config preservation. These run against the actual extracted binary with synthetic data only. The context guide is a required hashed payload within the unchanged64-member bound. Existing Windows ACL, MCP and repeated-help checks remain active; historical client and unexplained P1.6 Windows help observations retain their original scope/status.

### Capture integrity investigation

P1.7 source3840826 reproduced the historical Windows incomplete-help symptom during the mandatory32paired capture rounds: file capture omitted a middle block, pipe capture retained it. Keep that failed run/log and the exact assertion. Capture monitors now obtain size through os.fstat on retained handles, without querying/seeking the child-owned cursor; the same byte/time limits remain. Native workflow first records a controlled synthetic legacy-tell versus metadata-only comparison, preserving all bytes/hashes and distinguishing diagnostic legacy observations from mandatory metadata-control success. This tests the harness hypothesis; a passing rerun alone does not prove the historical root cause. Actual probe/native results and remaining uncertainty belong to the P1.7 report. No Rust/parser/ACL/capability change is made for this investigation.

Accepted P1.7 source f87f2c4 passed CI47080133519, Security47080133543 and Native47080143858. Windows controlled comparison reproduced legacy polling corruption while all metadata controls were exact; the active metadata-only helpers and full32paired help rounds passed. A separate existing storage test assumed unconditional success under hot writers despite a one-second acquisition deadline; its driver now has finite retries only for that exact pre-write timeout, requires80exact unique records, and checks no record on forced timeout. Production storage/ACL/deadline remain unchanged. Failed3840826/5490b3a runs and superseded/cancelled CI are retained without relabeling. Final evidence-only main is independently checked in delivered outputs.

## P1.8 audit health/recovery acceptance

Existing native Linux/Windows jobs will exercise owner health without creation/append, bounded full-schema diagnostics and explicit consent/hash-bound recovery from corrupt logs. Actual downloaded binaries must preserve the exact raw original in a private create-only snapshot plus private intent receipt before active reset, verify archive hashes/ACLs independently, retain corruption/denial failures and resume existing MCP/audit behavior. Current archive-member cap64 and all prior context/help/ACL/protocol checks remain; extend the existing Windows/security and CLI/security payload guides rather than adding a65th member. CI/security/native responsibilities and immutable actions/least privileges remain. Evidence and source-specific outcomes belong to the P1.8 report; this design is not a passed native test.

P1.8 engineering acceptance at 96a80bdb025617115678ed3f847f3d9432d6ca15: CI 47091117980 success, Security 47091118112 success, Native downloaded-artifact verification 47091127138 success. Directory sync/read-only creation refusal/owner access/private snapshot ACLs and actual recovery/resumed protocol were executed, not inferred from compile checks. Final docs-only main is independently validated in delivered outputs.

## P1.9 offline selected audit evidence verification

Extend existing source/native profiles, not workflow permissions or action references. Native downloaded Linux/Windows binaries must verify explicitly selected active/recovery evidence without runtime bootstrap, creation/append/repair or network access. Independently check strict aggregate/source fields, raw receipt matching versus metadata validity, exact unchanged synthetic evidence/config/entry inventory, safe both-channel output, selection/grant/busy/integrity refusals and unchanged MCP tools. Existing protected-DACL, confinement, context, recovery and capture controls remain mandatory. No discovered archives are selected automatically. Existing active file remains the read-lock/security anchor; archive-only verification with missing active storage is unavailable. Results remain pending until exact-source execution; P1.8 runs cannot attest P1.9.

P1.9 review tightened downloaded-binary acceptance before the first implementation push: two distinguishable schema-valid snapshots must verify successfully in caller-supplied order both archive-only and mixed with active. A real exclusive fcntl/msvcrt lock must yield exact bounded busy/exit1/no partial summaries/empty stderr, with unchanged files. Independent counter uses LF-only UTF8 framing and explicit operation typing. Corrupt-preserved snapshots remain separate exit1 metadata findings. Native execution remains pending until source-bound runner evidence.

P1.9 engineering acceptance at fa5a8c66dfec6c6177567a30a52b8a672b873511: CI 47106518802 success, Security 47106518722 success, Native downloaded-artifact verification 47106527844 success. Selected verification, actual exclusive-lock refusal, ordered valid snapshots, corrupt/raw separation, Windows snapshot/intent ACL rejection and existing native controls actually executed. Final docs/evidence-only main is independently checked in delivered outputs.
