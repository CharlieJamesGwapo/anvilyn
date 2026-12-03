# ANVILYN build tasks

> Current authorization, 2026-12-03: source commits/pushes to main, native CI and failure fixes are approved. Publishing, signing, tags and deployment remain prohibited. Exact acceptance evidence is in the 8C validation report.

- [x] M1 Foundation: workspace, CLI, strict configuration and tests
- [x] M2 Runtime lifecycle and health
- [x] M3 rmcp STDIO tools, resources, prompts and protocol tests
- [x] M4 Central security policy and attack tests
- [x] M5 Bounded context, manifests, tree, search and Git
- [x] M6 Skill discovery, validation, installation and update detection
- [x] M7 Audit persistence, redaction and query
- [x] M8 Documentation, CI and release preparation

## Evidence and decisions
- Initial inspection: empty directory except empty work/ and outputs/; no existing Git repository or test infrastructure; rustc/cargo absent from PATH and conventional installation paths.
- Toolchain installation is project-local under work/toolchain, without modifying shell profiles.
- User supplied complete architecture and ordered milestones, and explicitly requested immediate execution; no additional design approval gate imposed.


## Final local verification (2026-12-03, Asia/Manila)

- `cargo fmt --all -- --check` — passed.
- `cargo check --workspace --locked` — passed.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — passed.
- `cargo test --workspace --locked` — passed, 85 tests, zero failures/ignored.
- `cargo check --workspace --all-targets --locked --target x86_64-unknown-linux-gnu` — passed (compilation only).
- `cargo check --workspace --all-targets --locked --target x86_64-pc-windows-gnu` — passed (compilation only).
- Real binary STDIO tests cover legacy and current MCP flows, discovery/invocation/validation/denial, resources/prompts, malformed/oversized frames, EOF and both termination signals.
- Full milestone reports, source paths, architecture decisions, failures fixed and limitations: docs/DEVELOPMENT_LOG.md.

## Initial public-release gates (historical; current status below)

- Run hosted native Linux/macOS/Windows CI on the selected revision.
- Test actual agent clients and record their versions; supplied examples remain unverified.
- Configure a real remote repository, private security reporting and community contacts.
- Review dependency notices/licenses, external security assurance and signing expectations.
- Obtain explicit approval before pushing, tagging, publishing or deploying.

Milestone8 means release preparation is implemented; it does not mean public release or external acceptance is complete.

- Release build: `cargo build --release --locked -p anvilyn-cli` — passed on macOS arm64.
- Native optimized binary smoke: version/doctor/inspect/context and both MCP protocol flows with denial, synthetic-secret exclusion and EOF — passed.
- Workflow semantic lint: `work/release-tools/actionlint -color` — passed locally.
- Local documentation links, example JSON, example configuration inspection/context and example skill validation — passed.
- Final source-update addition: `skills updates --source PATH` reports newer local source content without applying it; included in the final 85-test suite.


## Milestone 8A — Local release acceptance (complete, 2026-12-03)

- [x] Inspect repository/Git history and rerun the existing85-test baseline (passed).
- [x] Implement reusable candidate packaging with complete notices/guides and secure no-overwrite behavior.
- [x] Implement bounded archive verification and opt-in native smoke validation.
- [x] Add unit/integration adversarial packaging tests and wire them into CI/workflows.
- [x] Record isolated installed-client connection/discovery observations without model requests.
- [x] Run full Cargo checks, script tests, workflow lint and real candidate validation; document remaining gates.


### Milestone 8A evidence

- Initial state: clean `codex/initial-build` at `1215f27db5f770bd94c593624d60eb2e687c82c8`; previous 85-test evidence inspected and the baseline rerun successfully.
- Runtime components, Cargo manifests/lockfile and policy ceiling were preserved. New functionality is maintainer packaging/verification, CI integration and scoped client validation.
- Final `cargo fmt --all -- --check`, workspace check, strict all-target/all-feature Clippy and all 85 Rust tests passed. Linux/Windows all-target cross-checks and optimized native build passed.
- `python3 -m unittest discover -s scripts/tests -v` passed 23 tests with zero failures/skips on this Mac, including both archive formats, malicious metadata/path/link cases, no-overwrite, compiler proxies, source-state accuracy and extracted-runtime STDIO acceptance.
- The real candidate passed checksum/inventory/payload verification, extracted version/doctor, all ten read-only tool definitions, inspection, path denial, synthetic credential exclusion and clean EOF.
- The actual project-local Rustup Cargo symlink was also used successfully for packaging; alias dispatch is preserved while default project-local tool candidates are excluded.
- Both workflows passed Actionlint. Documentation links and all six client JSON examples parsed; client evidence matched the current release binary digest.
- Codex CLI 0.144.6, Claude Code 2.1.293 and OpenCode 1.18.27 completed real local connection/discovery with networking denied. Codex additionally performed a resource read, direct inspection and traversal-denial call. No model turn/login/provider request was made. Scope and retained metadata-only evidence: docs/CLIENT_VALIDATION.md.
- Independent review findings in the new developer tooling were reproduced before fixes: hidden tar metadata expansion, ZIP directory allocation, lazy-fetch helpers, project-local tool lookup, staged/mode source state and Cargo proxy invocation. Their regression tests passed after fixes.
- Verification logs are retained under ignored work/release-acceptance/. The candidate records a dirty working tree and base revision; this continuation intentionally creates no commits, pushes, releases or deployments.

### Milestone 8A recommendation (historical)

Run the reviewed changes on native Linux and Windows (and hosted macOS CI when an approved remote is available), then validate Cursor/Gemini and broader interactive client flows. Those environments, maintainer contacts, external assurance, license/notice review and artifact signing/publication remain open release gates; local acceptance does not mark them complete.


## Milestone 8B — Native execution and workflow architecture (complete, 2026-12-03)

- [x] Public repository created and origin/main configured: https://github.com/CharlieJamesGwapo/anvilyn.
- [x] Owner authorized source commits/pushes to main, native CI execution and follow-up fixes.
- [x] Create authoritative docs/WORKFLOW_STRUCTURE.md before corresponding workflow implementation.
- [x] Implement shared CI commands, native downloaded-artifact verification, strict dependency auditing and exact-revision preparation gates.
- [x] Fix interrupted native evidence preservation; retain explicit local-vs-hosted labels and Windows ACL/symlink limitations.
- [x] Replace unmaintained unsafe-libyaml backend with deserialize-only serde-saphyr 2.2.0; declared Rust minimum 1.89, tested pinned toolchain 1.100.1. Fresh strict audit exited 0 without ignores (database revision retained in evidence).
- [x] Fresh local source checks: 86 Rust tests and 40 script tests, formatting, check, strict Clippy and optimized build passed.
- [x] Commit/push all reviewed source changes to main (no release artifacts or generated caches): initial source revision 50c6da1362b6aec250b3dc1df2eedd0f63972e58.
- [x] Execute and monitor actual ubuntu-latest/windows-latest workflow jobs, including artifact download/extracted execution.
- [x] Fix observed hosted failures without weakening policy and rerun relevant checks.
- [x] Record actual run/job/image/source/test evidence in ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md and commit/push reports.

No public software release, package publication, deployment or signing is authorized.

### First hosted execution findings

Initial CI/native runs exposed a Python 3.13+ adversarial tar-fixture construction incompatibility and Windows-only strict Clippy manual_async_fn failure. The fixture now writes bounded raw headers; platform-specific shutdown functions preserve early Unix signal registration. Local 40-script-test suite, CLI lifecycle tests and Windows-target strict Clippy validate the fixes; hosted reruns remain required. Initial run IDs: CI 46964931627, native 46964929629.

Second hosted findings: Ubuntu native downloaded-artifact execution passed in run46965508190, job143765211587. Windows Git status failed because Git rejects Rust canonical verbatim prefixes in GIT_DIR. Synthetic runner probes (CI46966373580) showed ordinary/relative paths succeed and canonical paths exit128. Fixed only Windows subprocess repository/worktree arguments to `.git`/`.` relative to the pinned root; canonical policy root and metadata validation remain unchanged. Added a spaces/Unicode project-root regression; hosted Windows rerun is required.

Third hosted findings (55c7f2a): Windows all67 applicable Rust tests passed, but tool fixtures wrote CRLF checksum sidecars and native harness path-string equality rejected equivalent verbatim/ordinary roots. Checksum fixtures now write exact LF bytes, canonical strict verification is retained and regression-tested, and root checks use filesystem identity (`samefile`). Failure-summary parsing also retains actual skipped counts. Hosted rerun remains required.

Further hosted findings: Windows ACL observation exceeded the generic15-second metadata subprocess timeout; its mandatory observation now has a bounded60-second budget, while build metadata keeps15seconds. The unit integration caller allows180seconds and retains failed check details. Linux candidate upload also hit eventual artifact visibility (download found zero IDs immediately after upload). Added an exact-ID/run/SHA availability check, bounded404-only retry and authenticated read-only API download; checksum/execution failures remain non-retried.

Functional acceptance succeeded on both platforms in run46968523083 at2f94fc8; CI46968515188 and Security46968515223 also passed. Retained Windows evidence honestly reported source_dirty:true because checkout line-ending conversion changed raw blob bytes. Added a byte-preserving `.gitattributes` policy, real autocrlf checkout regression and mandatory dirty-source rejection before hosted execution. Explicit rustup installation also removes the observed auto-install deprecation warning. Clean-source final hosted acceptance must be rerun before closure.

The clean-source Linux candidate atfae0cf5 had source_dirty:false but the direct-ID API became visible before the per-run listing used by download-artifact. Availability now polls that exact bounded listing for the uploaded ID, with regressions for unrelated/absent/duplicate IDs and finite retries. No checksum/execution errors are retried.

The Windows checkout regression itself exposed a checkout-index prefix portability failure. It now exercises a real local/no-hardlinks clone of its synthetic fixture with autocrlf enabled, retaining bounded fixture stderr on failure. No network or unrelated repository is involved. Native clean-source enforcement is unchanged.

### Milestone 8B final acceptance

- Source `0a8edc056da440176b6ca9ec64971ffa237020b7`: native run46971551807 passed on actual ubuntu-latest and windows-latest; both candidates reported source_dirty:false. Downloaded artifact identity, exact hashes, extraction/startup, MCP/denial/confinement/symlink/audit/EOF checks passed.
- CI46971327139 passed on Linux/macOS/Windows. Rust:87 passed on Linux/macOS,67 Windows-applicable tests, zero ignored. Tool suite:51 run; zero skipped on Linux/macOS, five explicit POSIX-only skips on Windows. Formatting, check, strict Clippy, doctests (zero cases), release builds and Actionlint passed.
- Security46971327014 passed: zero vulnerability advisories/warnings/ignores. Exact-revision release_gate.py exited0 after all three workflows passed.
- Actual runner/job/image/hash/exit/count data and remaining limits: ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md and docs/validation/2026-12-03/. Independent read-only review found no Critical/Important defects; it is not an external security audit.
- Windows audit ACLs were observed, not hardened. Private reporting, conduct contacts, four notice gaps/legal review, signing identity, broader clients and independent security assurance remain release gates. No signing, public release, tag, package publication or deployment occurred.

### Next recommended task

Milestone8C: Windows audit DACL enforcement and maintainer release readiness, followed by broader version-scoped client acceptance. Audit recovery remains later roadmap work.

## Milestone 8C — engineering/native acceptance complete; human release gates open

- [x] Inspect baseline, storage/audit code and historical native 8B evidence; preserve working components.
- [x] Write workflow architecture before workflow changes and document the narrow Windows security boundary.
- [x] Implement atomic protected effective-user-only DACLs in an isolated Windows helper; retain application unsafe-code prohibition.
- [x] Validate owner/every ACE/protection/type/reparse/link count using retained handles, recheck under OS lock before reads/appends, reject insecure stores without repair.
- [x] Add13 helper Windows SDK tests and three Windows storage integration tests; compile both Windows target families and execute on the recorded native runner.
- [x] Strengthen extracted-binary ACL inspection and unchanged insecure-directory/file rejection, with bounded subprocesses.
- [x] Add 14 read-only maintainer-readiness tests, explicit human responsibilities, threat model and P0–P4 expansion roadmap.
- [x] Preserve 93 existing raw notice blocks; add two verified exact-source supplements. Two winapi GNU notice gaps remain; no legal approval.
- [x] Local pinned Rust1.100.1 formatting/workspace/all-target/strict Clippy,91 Rust tests (zero ignored), release build and77 tooling tests (zero skipped) passed.
- [x] Linux cross-check and Windows GNU/MSVC strict Clippy/all-target checks passed; these are compilation only.
- [x] Actual Rust1.89.0 macOS/Ubuntu/Windows workspace/all-target checks and tests passed; Windows MSVC cross-check also passed. Native counts are in the final acceptance report.
- [x] Fresh strict cargo-audit passed: zero vulnerabilities/warnings/ignores; database95ffa3a6. Actionlint passed; internal review is not external security assurance.
- [x] Execute current-source ACL/security suites and extracted candidate on native Windows; exact evidence in 8C report.
- [x] Execute current-source hosted Linux/macOS CI and downloaded native Linux candidate acceptance.
- [ ] Resolve actual private-reporting/branch-control/notice blockers and pending human contacts/legal/signing decisions under separate authorization.

### Authorization and evidence boundary

The earlier test-specification commit `566ef5243ae439108c822ee6da0838b949dc87d5` was pushed under prior approval before the user prohibited further commits/pushes/source uploads. Its Windows CI test failed on inherited ACLs (`audit DACL must disable inheritance`), run46995805571/job143874762359; Ubuntu/macOS passed that older specification revision. It is red baseline evidence, not native proof for the replacement. That temporary restriction was later superseded by source-push/native-CI approval; all implementation is now on main. No settings changes, signing, tags, releases, public artifacts or deployment.

Current-source native execution subsequently passed under the renewed source-upload authorization. See the final acceptance section below; original restrictions/failures retain their historical scope.


### First 8C native execution findings (c34a58e)

Native run47002412095 retained two failures: Ubuntu artifact listing succeeded but its ZIP endpoint returned404; Windows storage ACL integration tests passed3/3, while helper tests passed9/11. Restrictive ACL fixture observation incorrectly depended on reopening the denied object; it now retains inspection/restore handles before mutation. Anonymous-user identity is now checked explicitly instead of assuming every anonymous logon token has an unqueryable SecurityAnonymous impersonation level; process identity fallback and access to the original private store remain forbidden. Added an actual invalid-SDDL SDK error regression. No runtime ACL policy or security assertion was weakened.

Added a bounded exact-artifact downloader with404-only retries, upload-ZIP/builder/sidecar hashes, bounded flat inventory and seven adversarial tests. The real prior Linux artifact passed this downloader locally. Authentication/network/integrity failures are not retried and raw download diagnostics/bodies are excluded from uploaded evidence. Full local tooling rerun passed75 tests after fixing Mac fixture paths to resolve the system temporary-directory symlink. Native rerun is required before acceptance.

## Next-generation developer experience increment

- [x] Inspect architecture/CLI/config/examples and write docs/superpowers/plans/2026-12-03-nextgen-dx.md before implementation.
- [x] Implement shared deterministic capability reasons and owner security inspect/explain, preserving actual allow/deny semantics and avoiding runtime/audit initialization.
- [x] Add an exhaustive decision matrix, real process no-write/secret-safe/config validation tests and a tested tutorial/configuration.
- [x] Add a Rust policy example compiled by all-target checks; run it locally.
- [x] Add a bounded local latency benchmark and real measurements; memory/workflow/concurrency/provider metrics remain explicitly unmeasured.
- [x] Produce ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md covering feature inventory, DX, CLI/install/examples/SDK/MCP/accessibility/performance/governance/migration and P0–P4 research.
- [x] Finish source-bound native acceptance for this increment and record actual final counts in the 8C report.
- [x] Structured Doctor findings implemented locally in the later P1 continuation below; new native acceptance is blocked.
- [ ] Completion, richer configuration/schema and advanced workflow/extension/provider/approval capabilities remain planned; no placeholder commands.


Windows follow-up atdcbb3e8: anonymous identity and retained-control-handle regressions passed. One fixture still assumed an inherited ACE marker would survive protected-DACL normalization. Microsoft documents that protecting the input descriptor clears inherited markers. The test now separately rejects the real SDK inherited-ACE descriptor, observes the kernel normalization and rejects a persistent propagation-flag filesystem fixture. Production continues to require flags0; no ACL entry is ignored or permitted. Original CI47003528390/job143902346944 failure retained.


## Final source acceptance, 2026-12-03

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open.

- [x] Native Linux91/Windows87 Rust tests, zero ignored;77 tooling tests, zero Unix/five explicit Windows skips.
- [x] Windows SDK helper13 and storage ACL integrations3, including actual owner/protected/every-ACE state and unchanged insecure stores.
- [x] Actual optimized downloaded binaries passed integrity/startup/help/init/runtime/MCP/denial/confinement/audit/redaction/EOF.
- [x] Format/check/all-target/strict Clippy/release build, native Ubuntu/Windows MSRV and strict fresh audit passed.
- [x] Source changes committed/pushed to main with explicit owner authorization; no signing/tag/release/deployment.
- [ ] Public release: private reporting/responders/conduct contact, branch policy, two notice gaps/legal review, signer/provenance and independent assurance remain open.

Next recommended task: close human release gates, then structured doctor findings and fresh intended-client acceptance. No advanced workflow/network/plugin/approval system was added.

## Structured Doctor — local P1 continuation (2026-12-03)

- [x] Inspect clean main9450d4f, accepted reports, architecture/CLI/policy/audit/config and actual prior CI status.
- [x] Write the scoped plan and ledger before implementation; use existing components and no new dependency.
- [x] Observe four initial failing process tests, then implement structured safe findings with compatible success fields/errors.
- [x] Cover configuration escalation/bounds, policy failure, no premature audit creation, corrupt/insecure history, shutdown capacity failure, no Git execution/secret echo and a runnable example.
- [x] Complete local full/MSRV/target checks, audits, documentation and fresh read-only review; record exact evidence in ANVILYN_PLATFORM_ENGINEERING_REPORT.md.
- [x] Native P1.1/P1.2 execution subsequently authorized and passed atc38cb76; exact evidence in the P1.3 report.
- [ ] Future stages: permission graph, security diff, replay, gateway and execution/provider budgets remain deferred; bounded simulation was implemented in P1.2.

At this historical local checkpoint, the restrictions superseded earlier push authority. Later explicit owner approval resumed source commits/pushes and native CI; no remote settings or security controls changed.

Local macOS results:104 Rust tests, zero ignored;77 tooling tests, zero skipped; formatting, workspace/all-target checks, strict Clippy, optimized build and Rust1.89 checks/tests passed. Linux GNU and Windows GNU/MSVC checks are compile-only; Windows MSVC strict Clippy passed. Actionlint and strict cargo-audit0.23.0 passed with zero vulnerabilities/warnings/ignored advisories. Notice inventory covers158 registry packages but retains two winapi GNU text gaps; readiness exits1 for private reporting, branch controls and those gaps. Historical hosted runs at9450d4f do not validate this uncommitted Doctor implementation. Next: authorized native validation of this exact source, then bounded nonexecuting policy simulation design.

## P1.2 — bounded simulation and later native acceptance complete

- [x] Preserve exact starting dirty tree/HEAD/index, review Doctor/report/examples/workflows and rerun available Mac baseline before feature edits (104 Rust/77 tooling passed).
- [x] Inspect legitimate native routes: no listed native/VM tool or matching installed application found; GitHub self-hosted runners0. Read-only historical base runs succeeded; source upload remains prohibited.
- [x] Add strict bounded capability-request/report types and pure Policy::simulate using the actual shared evaluator; no new rules engine, dependency or unsafe code.
- [x] Add owner-only policy simulate file/stdin CLI with real config, unchanged confinement/limits, fixed safe reports and denial exits; never construct Runtime or invoke tools/MCP/Git/network/write/grant APIs.
- [x] Add API/process bounds, malformed/conflicting policy, unknown/unsupported approval, read-only/no-execution/no-network, actual example, redaction, exit/serialization, FIFO/link/confinement tests.
- [x] Fresh review found positional arrays accepted by derived structs; independent root/step regression tests failed before object-only parsing fixed both. No duplicate-field or security restriction was weakened.
- [x] Finish source-bound post-review validation/report:124 Rust/zero ignored,77 tooling/zero skipped, full checks/MSRV/release/target compilation/Actionlint/strict audit passed locally; native-only cases explicitly unverified.
- [x] Native Linux/Windows execution of the preserved implementation passed atc38cb76 after explicit source-upload/native-CI authorization.
- [ ] Public-release readiness remains blocked on actual reporting/branch/notice and human review decisions; no administrative change is authorized.

## P1.3 — engineering/native acceptance complete; human release gates open

- [x] Inspect current main/HEAD/diff and preserve all33 starting modified/untracked paths; capture exact source inventory/modes/link identities and prior-report comparisons.
- [x] Confirm all180 P1.2 inventory files still match; audit Doctor/simulation/shared policy, STDIO/error/audit/redaction behavior without rewriting components.
- [x] Run fresh required Cargo format/check/strict Clippy/workspace tests/optimized build, Rust1.89 checks/tests, tooling, Linux/Windows target checks and Actionlint; retain actual results.
- [x] Run fresh advisory database audit, metadata/notice inventory and read-only maintainer snapshot; report actual findings without waivers.
- [x] Run additional optimized-binary finding/severity/remediation/unassessed-check and simulation JSON/exit/redaction/no-write contract cases, separate from Rust test counts.
- [x] Correct stale authorization in workflow documentation and update policy/CLI/security/architecture/onboarding acceptance limits; preserve existing workflow implementations.
- [x] Native Linux execution atc38cb76 passed:123 Rust/0 ignored,77 tooling/0 skipped and downloaded/extracted binary acceptance.
- [x] Native Windows execution atc38cb76 passed:115 Rust/0 ignored,77 tooling run/5 POSIX skips, helper13/storage3, Doctor/simulation and downloaded binary checks.
- [ ] Resolve existing reporting/branch/notice and human release gates under separate appropriate authorization; no settings or approval state changed.

Local counts:124 Rust tests/zero ignored per toolchain,77 tooling tests/zero skipped, nine additional optimized-binary contract cases. Strict audit has zero advisories/warnings/ignores; readiness exits1 for unchanged reporting/branch/notice blockers. No product code or dependency changed.

The earlier local checkpoint was incomplete. Following renewed authorization, P1.3 native engineering gates passed atc38cb76; exact source hashes/commands/counts and remaining human gates are in ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. P1.4 should close maintainer/legal/client acceptance gates before new execution features.

## P1.3 native execution authorization resumed

The owner now authorizes source commits/pushes to main, native Linux/Windows CI and failure fixes. This supersedes earlier local-only restrictions. Existing source is preserved. Publication, signing, tags, deployment and security-setting changes remain prohibited. Native acceptance is pending actual exact-source CI/security/downloaded-binary results in ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. No earlier blocked status is silently presented as a pass.

## P1.3 exact-source hosted acceptance

Accepted implementation: c38cb76c4b63ac017c1bb345848b1b13fd337b35. CI47024987582, Security47024987438 and native47024990462 passed. Mac124/Linux123/Windows115 Rust tests, zero ignored; tooling77 run per platform, zero Unix/five explicit POSIX-only Windows skips. Native helper13/storage3 and strict current advisory audit passed. Both downloaded source-clean candidates passed integrity/startup/CLI/config/MCP/denial/confinement/symlink/audit/privacy/EOF checks. No implementation/workflow failure needed a fix; no gate waived. Public-release readiness still fails on reporting/branch/two notice gaps and human approvals. No publishing/signing/tag/deployment/settings change. The following evidence commit changes documentation only and is verified separately.

## P1.4 — notice provenance and maintainer readiness

- [x] Preserve clean mainca2213b baseline and existing runtime/security/ACL behavior; no dependency or root-license change.
- [x] Match both published winapi GNU0.4.0 archive checksums and all1390/1419 original members to pinned9497609 upstream source; explicitly retain the unrecorded unique-publishing-checkout limitation.
- [x] Preserve all95 prior raw notice blocks; add verified MIT text and independently match Apache text, closing two technical collection gaps.
- [x] Add failing-then-passing raw notice/CLI/readiness/provenance regressions, strict shared validation and an offline bounded source verifier.
- [x] Add pending maintainer decision/evidence worksheet and synchronized license/security/setup/checklist/workflow documentation without inventing approval or changing settings.
- [x] Fresh local checks124 Rust/91 tooling, current strict audit and GET-only readiness evidence complete; implementation644f157 passed exact-source CI/Security/native Linux/Windows, including ACL/helper/storage and downloaded provenance payload verification. See P1.4 report.
- [ ] Human reporting, branch policy, legal/distribution, conduct/security responders, publisher identity, independent assurance and intended-client decisions remain pending and separately authorized.

Current source/evidence and next task: ANVILYN_P1_4_MAINTAINER_READINESS_REPORT.md. No publication/signing/tags/deployment/security-setting changes.

P1.4 initial exact-source CI47037895895/Security47037895856/Linux native47037899949 passed; Windows native failed on an unrelated dependency-free metadata fixture lock-generation20sec timeout, after115 Rust/helper13 passed. Failure retained. Fixed fixture lock input and pinned its compiler, retaining real locked/offline metadata and all source-security assertions; regression RED→GREEN and corrected local124 Rust/91 tooling/full checks passed. At that checkpoint native acceptance was pending; corrected-source acceptance is recorded below, with no gate waived.

P1.4 accepted implementation `644f157b0b82d84efd4a54393bc77c88c9f1ffef`: CI47039767291, Security47039767263, native47039768850. Actual Linux123/Windows115/macOS124 Rust, zero ignored;91 tooling per platform, zero Unix/five explicit POSIX-only Windows skips. Windows helper13/storage3 passed, downloaded candidates match new provenance payloads, strict audit clean and notice inventory158 packages/96 blocks/0 gaps. The initial native fixture failure was fixed; corrected-source round passed. Report/evidence/provenance clarification follow-up will receive independent final-main verification. Remaining readiness is FAIL for unchanged private reporting/branch controls; all human/legal/contact/publisher/client decisions remain pending. No prohibited remote/security/release action occurred.

## P1.5 — maintainer and intended-client acceptance

- [x] Preserve clean e2fad7a baseline and inspect current reports, installed clients/local schemas and prior version-scoped evidence.
- [x] Add verification-only bounded metadata observer/proxy with RED/GREEN adversarial/redaction/correlation/limits/history/real-server cleanup tests; no Rust/runtime/dependency changes.
- [x] Prepare fresh credential-free synthetic client sessions and calibrate OS network/protected read/write denial.
- [x] Add concrete maintainer handoff/tabletop and client acceptance procedures without inventing people/approval or changing settings.
- [x] Execute clean corrected-source named-client probes and retain functional passes, full-session incomplete records and unavailable scopes with source/binary/client hashes.
- [x] Complete local124 Rust/104 tooling and corrected-source CI/Security/native Ubuntu/Windows, Windows helper13/storage3 and downloaded payload acceptance; report/evidence follow-up main verified separately.
- [ ] Human/admin/legal/publisher/intended-client approval gates remain separately pending.

Current report: ANVILYN_P1_5_CLIENT_MAINTAINER_ACCEPTANCE_REPORT.md. No publication/signing/tags/deployment/security-setting change.

P1.5 accepted engineering source `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`: CI47050670433, Security47050670709, native47050706003, allsuccess. Actual Rust123Linux/115Windows/124macOS,104 tooling per platform with five explicit Windows POSIX skips. Named-client acceptance remains PARTIAL: Codex functional cases2/2, relay closing incomplete in one; Claude discovery/runtime audit passed but invocation/relay exit unverified; OpenCode discovery/shutdown passed, invocation untested; Cursor absent/Gemini default trust blocked. Maintainer/public-release readiness remains FAIL, all human reviews unreviewed, no settings/prohibited release action. See P1.5 report.

Additional P1.5 availability check: workspace-only pinned Gemini0.72.0 installation (scripts disabled), version/help0, two health commands0 but STDIO suppressed by default untrusted-folder policy, no MCP initialization. No trust override/settings change/auth/model call. Documentation checkpoint dirty; observer/binary hashes match accepted components. Test-tool npm audit0, declared vulnerabilities0; optional keytar deprecation remains documented/unresolved. Gemini remains BLOCKED; production dependency graph unchanged.

## P1.6 — guided project understanding

- [x] Preserve clean fec83ef baseline and source inventory; inspect current CLI/Doctor/policy/context and historical client evidence.
- [x] Implement real owner-only client previews for six native schemas, strict real-config/policy validation and safe absolute argument serialization, without client/settings/runtime/audit changes.
- [x] Implement guided onboard via actual Doctor checks and additive capability decisions, truthful lifecycle persistence, config-bound next steps and fail-closed/no-repair behavior.
- [x] Add meaningful RED/GREEN CLI/path/config/policy/audit tests and real nine-tool MCP walkthrough; preserve failure evidence.
- [x] Prepare guide/fixture, reconcile current roadmap, update security/architecture/client/workflow docs and require exact guide/fixture candidate payloads.
- [x] Finish local Cargo/tooling/MSRV/security/notice/lint checks and independent review/fixes:140 Rust/108 tooling, all applicable checks0.
- [x] Complete clean exact-source native acceptance at 88662da1b9ae320cfd63dcadfdf72d823f79c1e3: Linux139 Rust, Windows128, macOS140;109 tooling/platform, five Windows POSIX skips; all Cargo/MSRV/CI/security/native gates0.
- [x] Record accepted checkpoint results/hashes/limits and prepare the report/evidence follow-up; final-main completion proof is delivered separately under outputs and GitHub runs.
- [ ] Human/admin/legal/publisher/intended-client qualification remains separately pending; P1.5 results remain historical, preview is not connection evidence.

Plan: docs/superpowers/plans/2026-12-03-p1-6-onboarding.md. Report: ANVILYN_P1_6_GUIDED_ONBOARDING_ACCEPTANCE_REPORT.md (native engineering PASS at 88662da; final report follow-up verified separately). Proposed next product increment: P1.7 task-focused bounded context and receipts. No publishing/signing/tags/deployment/settings change.

P1.6 accepted source `88662da1b9ae320cfd63dcadfdf72d823f79c1e3`: CI 47062892135 success, Security 47062891976 success, Native downloaded-artifact verification 47062892402 success. New guide/fixture hashes and actual onboard lifecycle/preview no-mutation checks passed downloaded native binaries. Historical clients and human release gates remain partial/pending.

P1.6 final follow-up adds32paired help-capture rounds (64calls) to110tooling tests. Local full release-binary tooling passed; exact final-source native execution is required and recorded in the delivered report. Initial3be507a Windows help failure remains an open, non-reproduced release-quality investigation, not a claimed fix. Runtime/CLI/packaging unchanged from accepted88662da.

## P1.7 — task-focused context and source receipts

- [x] Preserve existing implementation; record clean baseline b8ec5a7 and a reproducible source inventory.
- [x] Add deterministic bounded literal task selection, original line ranges, reasons, omissions and sanitized-source/excerpt/root receipts using existing policy enforcement.
- [x] Add strict bounded receipt decoding and fresh/changed/unavailable verification under current grants/root/exclusions and measured I/O budgets.
- [x] Add owner CLI plan/verify with mandatory private audit, stable exit semantics, no project/config repair and unchanged legacy context/MCP behavior.
- [x] Add real policy/planner/CLI tests, deterministic partial-read/enumeration fault regressions and independent native extracted-binary hashes/audit-delta assertions.
- [x] Complete one independent review and address its six findings without reducing security restrictions.
- [x] Complete final local Cargo/tooling/MSRV/lint/security evidence:168 Rust/116 tooling,0ignored/skips; strict audit0findings, notices158/96/0, readiness1 retained.
- [x] Push authorized source f87f2c457eb320ea2ed8e216c4a770e549a51ec2; native downloaded Linux167/Windows155 Rust, macOS168,116tooling (Windows5POSIX skips), hosted/MSRV/security/native gates all0.
- [x] Record source-bound results and remaining client/human gates; independently verify final evidence-only main in delivered outputs.

Design: docs/superpowers/specs/2026-12-03-p1-7-context-design.md. Plan: docs/superpowers/plans/2026-12-03-p1-7-context.md. Guide: docs/CONTEXT_PLANNING.md. Report: ANVILYN_P1_7_TASK_CONTEXT_ACCEPTANCE_REPORT.md (native engineering PASS at f87f2c4; final main independently verified in outputs). Hashes cover sanitized views, not hidden raw bytes or authorship; no atomic snapshot or complete secret detection is promised. Original P1.6 Windows incomplete-help observation remains an unexplained release-quality investigation. Named-client results remain historical/partial P1.5. Public-release human gates remain pending; no publishing, signing, tags, deployment or settings change.

P1.7 initial3840826 native Windows FAILED mandatory full-help capture at round26, despite passing CI/Security/Linux. Failure retained; capture helpers now use metadata sizes and three regressions, controlled native probe added. Latest local168Rust/116tooling/MSRV/checks pass. Native acceptance for the corrected exact source is pending; historical help root cause remains under investigation.

P1.7 native5490b3a Windows FAILED existing concurrent writer unconditional-success test on the enforced1second acquisition timeout; failure preserved. Test-only contract correction retains deadline/ACL/fail-closed production code, bounds retry to exact pre-write timeout and requires80exact unique records plus no record on forced timeout. Full local168Rust/116tooling/MSRV/allgates0. Windows controlled capture reproduced legacy corruption4/4 while metadata controls4/4were exact; corrected-source native acceptance pending.

P1.7 accepted source `f87f2c457eb320ea2ed8e216c4a770e549a51ec2`: CI 47080133519 success, Security 47080133543 success, Native downloaded-artifact verification 47080143858 success. Independent downloaded-candidate hashes, fresh/changed/missing/denied sources, seven-operation28-record audit deltas and source/config preservation passed. Native acceptance is separate from historical clients and pending human release gates.

## P1.8 — audit health and owner-controlled recovery

- [x] Inspect clean aa16900 baseline, prior acceptance and current locks/ACL/runtime architecture; document design/plan and workflow map first.
- [x] Implement existing-only private maintenance handles, bounded snapshots, create-only verified/flushed raw evidence+intent, same-lock in-place owner reset and metadata recovery event.
- [x] Add read-only full-schema health, capacity warnings, archive checksum verification, real Config/audit_recent/explicit write consent and stable safe output/exits; preserve legacy audit/MCP.
- [x] Add real filesystem/CLI/schema/capacity/contention/stale/collision/concurrent/failure-boundary tests and Windows access-mode/archive-ACL tests.
- [x] Extend actual downloaded-binary native checks for raw preservation, independent hashes/private permissions, blocked corrupt runtime, resumed MCP and recovery non-exposure; retain original RED/fault evidence.
- [x] Complete local192Rust/120tooling,0ignored/skips; full Cargo/MSRV/release/lint/strict audit/notices and one independent review/fixes.
- [x] Accept exact source 96a80bdb025617115678ed3f847f3d9432d6ca15: nativeLinux192Rust,Windows179,macOS192;120tooling/platform (five WindowsPOSIXskips); current CI/MSRV/security/downloaded gates all0.
- [x] Version accepted results/evidence and document final-main verification; independently executed final results and exports are delivered in outputs.

Guide: docs/CLI_REFERENCE.md P1.8; design/plan: docs/superpowers/{specs/2026-12-03-p1-8-audit-design.md,plans/2026-12-03-p1-8-audit.md}. Report: ANVILYN_P1_8_AUDIT_RESILIENCE_ACCEPTANCE_REPORT.md (native engineering PASS at 96a80bd; final main independently verified in outputs). No automatic cleanup/rollback/ACL repair; post-reset failures can leave active empty/partial with original snapshot retained. No universal power-loss/authenticity guarantee. Human/client/release gates remain pending; no publishing/signing/tags/deploy/settings changes.

P1.8 accepted source `96a80bdb025617115678ed3f847f3d9432d6ca15`: CI 47091117980 success, Security 47091118112 success, Native downloaded-artifact verification 47091127138 success. Actual Linux directory-sync regression, Windows16helper/3storage ACL cases, private raw snapshot/intent hashes/permissions, no-create/denials, resumed MCP/audit and reserved owner non-exposure passed. Human/client/release decisions remain pending; no prohibited action.

## P1.9 — offline selected audit evidence

- [x] Inspect clean a80255f baseline and preserve existing implementation/history; write design/plan/workflow map.
- [x] Implement explicit private existing-store selection (16 sources,16MiB/source,32MiB total) under one shared bounded lock; reuse existing platform security.
- [x] Add owner audit verify with real config/grant, strict shared schema and separate snapshot integrity, privacy-bounded ordinal reports and no partial success/mutation.
- [x] Add Rust/CLI/storage/native harness negative controls and actual Windows snapshot/intent ACL mutation tests.
- [x] Complete full local206Rust/122tooling,206MSRV/security/lint/notices/extracted-binary validation and one fresh review/fixes (all five findings corrected).
- [x] Push/accept exact source fa5a8c66dfec6c6177567a30a52b8a672b873511: nativeLinux205Rust/Windows192/macOS206;122tooling/platform (Windows5POSIXskips), CI/MSRV/security/downloaded gates all0.
- [x] Version accepted report/evidence/docs and define independent final-main verification/export procedure; final-main results are delivered in outputs only after execution.

Design/plan: docs/superpowers/specs/2026-12-03-p1-9-evidence-design.md and docs/superpowers/plans/2026-12-03-p1-9-evidence.md. Native engineering PASS at fa5a8c6; independent final-main results are delivered separately in outputs. Existing active anchor required even archive-only; copied-file import, authenticity/completeness/chronology/reset proof and release/client approval remain outside this feature. No publishing/signing/tags/deploy/settings changes.

P1.9 initial22382ae Linux CI47105616213 failed startup contention in the existing concurrent-writer test. Original failure retained. Prepare four independent handles before hot writes; keep exact80unique records and all bounded failures. Add forced startup-timeout/no-mutation/reopen regression. Corrected-source local206Rust/122tooling/206MSRV passed; at that checkpoint native acceptance was pending, with actual accepted-source results recorded below. No production deadline/security/retry change.

P1.9 accepted source `fa5a8c66dfec6c6177567a30a52b8a672b873511`: CI 47106518802 success, Security 47106518722 success, Native downloaded-artifact verification 47106527844 success. Actual valid multi-snapshot order, held-lock busy/clean channels, corrupt-preservation distinction, source/config preservation, private ACL changes, all prior MCP/confinement/capture checks passed. Human/client/release gates remain pending; no prohibited action.
