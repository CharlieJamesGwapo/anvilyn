# Development log

The user-authorized master specification is preserved in MASTER_BUILD_INSTRUCTIONS.md. Build evidence and milestone reports follow here.

## Initial architecture rulings
- Fresh empty project initialized on codex/initial-build in the user-authorized directory; no existing branch/work to isolate. No extra worktree or commit required for scaffolding.
- Official sparse registry metadata and SDK documentation inspected before selecting versions. rustup stable reports Rust 1.100.1. Project toolchain/cache remain under ignored work/.
- Fable-mode parallel delegation: core/policy, context, and skills each own isolated crates; coordinator owns storage/audit/MCP/CLI/integration/docs.
- Local structured JSONL with OS file locking chosen over a database: audit has append/query needs only, bounded retention, no external database. Failure to persist an invocation fails closed.

## Milestone 1 — Foundation
- Implemented: eight-crate Cargo workspace, locked dependencies, pinned Rust 1.100.1 toolchain, complete Clap command tree, strict TOML defaults and validation.
- Files: root Cargo.toml/Cargo.lock/rust-toolchain.toml; crates/anvilyn-core/{src,tests}; crates/anvilyn-cli/{src,tests}; all crate manifests; .gitignore.
- Decisions: edition 2024; shared core errors/configuration; project root can narrow within the owner-selected configuration directory. Defaults never grant mutations, execution or network.
- Executed: final cargo check --workspace --locked; core tests (9 total including later executable-resolution regressions); CLI integration tests (10, shared with later milestones).
- Result: passed. Malformed/unknown/elevated configuration and CLI init refusing overwrite are exercised.
- Known issues/security: configuration/binary must remain owner-controlled; no original files existed to preserve. Next: runtime.

## Milestone 2 — Runtime
- Implemented: validated service assembly, lifecycle readiness/health, metadata startup/shutdown records, status/doctor, EOF/SIGTERM/SIGINT handling and bounded Tokio shutdown.
- Files: core lifecycle.rs; mcp runtime.rs; CLI main.rs and CLI tests.
- Decisions: one foreground STDIO process per client; no daemon, listener, task scheduler or orphan service. Status reports its own initialized runtime. Blocking filesystem operations run on bounded concurrent MCP workers.
- Executed: core lifecycle tests, MCP runtime integration tests (4), CLI process tests (10 shared).
- Result: passed, including termination with stdin still open, before handshake and after initialization.
- Known issues/security: no remote daemon status exists; OS filesystem I/O is not a hard real-time guarantee. Next: MCP.

## Milestone 3 — MCP
- Implemented: rmcp 3.12.1 STDIO, ten typed read-only tools, effective discovery, safe structured errors, context resource and project-review prompt.
- Files: crates/anvilyn-mcp/{src/inputs.rs,src/server.rs,src/runtime.rs,tests/runtime.rs}; CLI STDIO host/tests.
- Decisions: every successful content route enters the central audited dispatcher; resource/prompt policy maps to project_context. 64 KiB frame cap, 8 KiB argument cap, bounded concurrent workers, stderr-only safe diagnostics.
- Executed: runtime suite and real binary JSON-RPC tests for 2025-11-25 initialize/initialized, 2026-07-28 direct request metadata, tools/list/call, invalid parameters/unknown tools/denials, resources/prompts, malformed/oversized frame recovery and EOF.
- Result: passed. Each of ten tools has a successful dispatcher test and an audited result.
- Known issues/security: actual Codex/Claude/Cursor/Gemini/OpenCode clients have not been connected. SDK/protocol tests do not establish universal compatibility. Next: policy security.

## Milestone 4 — Security
- Implemented: central allowlist and fixed permission ceiling; strict portable relative paths; capability-relative no-follow component opens; bounded regular-file reads; hard and owner exclusions; safe public errors.
- Files: crates/anvilyn-policy/{src,tests}; core config/executables; context Git hardening and tests.
- Decisions: reject internal symlinks too; project configuration never enables writes or shell/network. Git is resolved to an absolute executable outside project/source/cache. All Git metadata is preflighted within entry/depth budgets; linked layouts, includes and filters fail closed.
- Executed: policy 13, core 9, context 18 tests; independent helper-execution probe reproduced a clean-filter flaw, then regression RED→GREEN blocked it. Project-local executable lookup and metadata symlink regressions also passed.
- Result: passed; independent reviews found concrete issues and fixes were verified. No claim of external security certification.
- Known issues/security: this is not an OS sandbox; same-user concurrent filesystem mutation and hardlink provenance remain outside the guarantee. Secret-looking names and lines are protected, but arbitrary secrets in ordinary source cannot all be identified. Next: context.

## Milestone 5 — Context
- Implemented: Rust/Node/Python/Go/Java/Swift and additional manifest detection; selected metadata, bounded tree/literal search, configured exclusions and restricted policy-visible Git status.
- Files: crates/anvilyn-context/src/{lib,manifests,traversal,git}.rs and tests/context.rs.
- Decisions: no external indexing/provider. Literal search omits sensitive-looking lines; results carry truncation. Git output/time is bounded; optional Git-dependent errors remain safe.
- Executed: context 18 tests for manifests, clean/dirty Git, overrides, exclusions, helpers, metadata layouts, tree/search limits and symlinks.
- Result: passed. Both example configuration roots inspected through the CLI.
- Known issues/security: linked worktrees, custom filter/includes and over-budget metadata intentionally fail closed; no automatic whole-filesystem indexing. Next: skills.

## Milestone 6 — Skills
- Implemented: bounded SKILL.md discovery, Agent Skills frontmatter validation, duplicate reporting, metadata inspection, dangerous-instruction warnings, local and pinned HTTPS Git installation, receipts and local change detection.
- Files: crates/anvilyn-skills/{src,tests}; CLI skills commands; skills/example-skill.
- Decisions: CLI-only explicit --allow-write, plus --allow-network and full 40-character commit pin for Git. Bare object extraction avoids checkout/filter/hook/script execution. Refuse overwrite; write receipt last. Fetch cache retained, partial failures leave incomplete destination without destructive cleanup. Update detection covers installed-file drift plus an explicit owner-selected local source comparison against the installed receipt. The comparison reports changed/new/removed files without applying updates or fetching remote branches.
- Executed: skills 23 tests plus CLI local-install opt-in/no-overwrite inspection/update test. Tests include malformed/duplicate metadata, symlinks, FIFO, exclusions, binary assets, new-file drift, pinned objects and executable lookup.
- Result: passed; Windows-target skills compilation also passed. No real remote repository was installed or contacted by verification tests.
- Known issues/security: installed instructions remain untrusted; warnings are heuristic. Remote latest-version tracking is deliberately absent; inspect a new immutable revision explicitly. Next: audit.

## Milestone 7 — Audit
- Implemented: private bounded JSONL, process/thread locking, durable append, newest-first queries, fixed metadata redaction, started/success/deny/invalid/error records and fail-closed behavior.
- Files: crates/anvilyn-storage/{src,tests}; crates/anvilyn-audit/{src,tests}; central runtime and owner-operation dispatch.
- Decisions: 16 MiB capacity, 4096-byte record limit, 1 MiB query tail, 1-second lock wait. No raw arguments, content, environment, URLs or error strings accepted. Unknown operation names normalize to unknown. Corrupt/truncated tail refuses further appends/restart; startup validates bounded recent records. No automatic rotation/deletion.
- Executed: storage 6 + audit 2 + runtime 4 tests; independent 100-call busy-load probe produced 100 responses and audited 87 busy denials. Truncated-tail and lock-contention regressions were observed failing before fixes, then passed.
- Result: passed.
- Known issues/security: not signed/tamper-evident. Unix 0600/0700 enforced, Windows inherits owner ACLs. Capacity/recovery needs an explicit owner-managed archive procedure. Next: release preparation.

## Milestone 8 — Release preparation
- Implemented: MIT/community files; full architecture/config/security/install/MCP/client guides; sample project/skill; native Linux/macOS/Windows CI; manual artifact-only release workflow; inactive funding configuration and release checklist.
- Files: root community documents, THIRD_PARTY_NOTICES.txt, docs/, .github/, examples/, skills/example-skill/.
- Decisions: no invented remote repository, maintainer contact or sponsor account. No release publishing/tagging/deployment automation. Protocol and client compatibility claims remain separate.
- Executed final source checks: fmt, workspace check, strict Clippy, all 85 tests and Linux/Windows all-targets cargo check passed. Workflow lint, example parsing/CLI use and packaging-mechanics checks passed. Optimized release build and native artifact smoke test are recorded below when finished.
- Known issues/security: hosted native CI has not run; cross-checks are compilation only. Native client integration, maintainer contact/private reporting setup, third-party obligation review, signing and publication approval remain release gates. Next: maintainer review and native/client validation, then explicit approval for any remote action.

### Final requirement review and release build
- Added a real offered-source update comparison, `skills updates --source PATH`, after distinguishing it from installed-file drift. The CLI regression was observed failing on unsupported --source, then passed after wiring the implementation. Six additional skills regressions cover source changes, limits, authorization and invalid receipts; installation remains unchanged.
- Optimized `cargo build --release --locked -p anvilyn-cli` passed on macOS arm64. Release binary `--version`, doctor, inspect and context passed. Real release-binary STDIO probes passed both protocol flows, path denial, secret-file/environment exclusion and EOF; metadata-only audit excluded the synthetic credential sentinel.
- Final code verification was repeated after the source-comparison addition; final counts/results are in TASKS.md and the delivered verification report. CI workflow lint and documentation/example checks also passed.


## Milestone 8A — Local release acceptance continuation

The owner selected release validation after repository inspection confirmed the original eight implementation milestones were locally complete. The initial checkout was clean at 1215f27; its 85-test baseline passed again. Working runtime components were preserved.

**Implemented:** version-controlled `scripts/release.py` package/verify commands; complete candidate notices/guides/client examples; strict safe archive inventory, bounded gzip expansion and ZIP directory preflight; no-overwrite output pairs; per-file hashes; conservative HEAD/index/worktree provenance; default external tool resolution preserving Rustup aliases; offline metadata with Git transports/lazy fetch disabled; explicit opt-in extracted-native version/doctor/STDIO acceptance. CI and the manual artifact workflow now consume the same tested script. No remote publication logic was added.

**Files:** scripts/release.py, scripts/tests/test_release.py, .github/workflows/{ci,release}.yml, .gitignore, docs/{RELEASE_VALIDATION,CLIENT_VALIDATION,AGENT_INTEGRATION,RELEASE_CHECKLIST}.md, examples/clients/opencode-v1.json, README.md, CHANGELOG.md, IMPLEMENTATION_PLAN.md and TASKS.md. No Rust implementation, manifest, lockfile or original test was rewritten.

**Verification:** 85 Rust tests and 23 release-tool tests passed. Formatting, workspace check, strict Clippy, Linux/Windows all-target compilation checks, native release build and Actionlint passed. The real macOS candidate passed metadata/checksum/content validation and extracted STDIO acceptance, including inspection, traversal denial, synthetic credentials and EOF. Packaging through the real Rustup Cargo symlink also passed. Unit regressions were observed failing before the associated metadata/resource/proxy fixes and passed afterward.

**Actual clients:** Codex CLI 0.144.6, Claude Code 2.1.293 and OpenCode 1.18.27 connected and discovered all ten tools with outbound network denied and isolated configurations. Codex also read a context resource and invoked successful inspection plus a denied traversal directly through the local app-server API. No model request, login or personal-configuration mutation occurred. Version-specific scope, protocol revisions and metadata evidence are documented in CLIENT_VALIDATION.md.

**Security/limits:** the release tooling is an owner-invoked build tool, not a new MCP capability or OS sandbox. Default verification never executes artifacts; --smoke is explicit owner execution of a trusted native candidate. Integrity hashes do not establish authenticity. Generated partial candidates and verification fixtures/audits are retained. Current work is deliberately uncommitted and artifact metadata records that state. Native hosted CI, absent clients, broader UI/model flows, maintainer setup, external security assurance, license/notice completion, signing and publication approval remain open. Next: native Linux/Windows execution and remaining client checks.

## Milestone 8B native execution acceptance — 2026-12-03

The owner authorized source commits/pushes to main and native CI, superseding the earlier local-only restriction. All reviewed project changes were pushed to CharlieJamesGwapo/anvilyn without releases, tags, signing or deployment.

Clean-source acceptance revision: `0a8edc056da440176b6ca9ec64971ffa237020b7`. CI46971327139, Security46971327014 and native46971551807 all passed. Linux/macOS:87 Rust tests; Windows:67 applicable Rust tests; zero ignored. Tool suite:51 tests, five explicit POSIX-only skips on Windows and none on Unix. Workspace formatting/check/strict Clippy, doctests (zero cases), optimized builds and workflow lint passed. Exact-revision release gate exited0.

Hosted failures were retained and fixed: Python adversarial tar fixture construction, Windows-only async Clippy, Git canonical-prefix subprocess paths, checksum CRLF fixtures, directory identity comparison, mandatory ACL observation cold-start budget, eventual per-run artifact-list visibility, and byte-preserving source checkout/enforcement. The checkout regression uses an actual synthetic local/no-hardlinks clone with autocrlf enabled. No policy ceiling or required check was weakened.

The initial unsafe-libyaml maintenance advisory was resolved with deserialize-only serde-saphyr2.2.0; strict audit has zero advisories/warnings/ignores at recorded RustSec revision. Full narrative and unmodified runner/command/package/audit summaries: ../ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md and validation/2026-12-03/. Read-only independent review found no concrete Important/Critical source defect; no additional suite was run by that reviewer and no external security/legal approval is claimed.

Windows DACL privacy is still inherited/owner-provisioned; contacts/private disclosure, notices/legal review, signing/provenance and broader interactive client acceptance remain open. No public release-preparation workflow was dispatched.

## Milestone 8C — local implementation; native acceptance incomplete

Implemented isolated Windows protected owner-only creation, retained-handle checks, explicit insecure-store rejection and per-operation revalidation. Added 11 helper and three storage Windows tests; strengthened real extracted-binary permission enforcement/negative fixtures. Prepared MSRV jobs, read-only readiness tooling (14 tests), verified notice supplements and substantive maintainer/security/governance/roadmap documentation. Existing Unix behavior and redaction remain intact.

Actual local acceptance: pinned Rust1.100.1 format/check/all-target/strict Clippy, 87 Rust tests/zero ignored, optimized build and 68 Python tests/zero skipped passed. Rust1.89.0 macOS checks/87 tests and Windows MSVC compile-only checks passed. Linux all-target cross-check, Windows GNU/MSVC strict Clippy and Actionlint passed. Strict fresh RustSec audit0.23.0/database95ffa3a6 exited0, no findings/warnings/ignores. Notice inventory covers158 registry packages but two winapi GNU text gaps and human legal review remain.

Original baseline Windows test failure at566ef52 was preserved (`audit DACL must disable inheritance`, CI46995805571). Local Windows Clippy initially failed on unnecessary stderr mutability and unused capability dependencies; corrected mutability and target-conditional dependencies, then strict target checks passed. New ACL validator/negative-case tooling assertions and readiness tests failed before implementation, then passed. Native Windows security tests for the replacement have not executed. The final report retains original logs and exact commands.

The test-spec push predates the latest local-only restriction. No subsequent commits/pushes/source uploads or settings changes occurred. Current native Linux/Windows testing is blocked without an authorized native source-execution route. Readiness inspection remains failed for disabled private reporting, absent observed branch controls and two notice text gaps. Human contacts, legal review, independent assurance and signing/provenance remain pending. No tags, signing, publishing or deployment. Next: native acceptance of the exact implementation, then maintainer gates; 8C remains incomplete.


### Native acceptance authorization resumed

On 2026-12-03 the owner explicitly authorized committing/pushing all changes to main and running/fixing native Linux/Windows CI. This supersedes the preceding source-upload restriction. Publication, signing, tags and deployment remain prohibited. Current-source results will be recorded separately from the local snapshot and old baseline failure.


### First 8C native execution findings (c34a58e)

Native run47002412095 retained two failures: Ubuntu artifact listing succeeded but its ZIP endpoint returned404; Windows storage ACL integration tests passed3/3, while helper tests passed9/11. Restrictive ACL fixture observation incorrectly depended on reopening the denied object; it now retains inspection/restore handles before mutation. Anonymous-user identity is now checked explicitly instead of assuming every anonymous logon token has an unqueryable SecurityAnonymous impersonation level; process identity fallback and access to the original private store remain forbidden. Added an actual invalid-SDDL SDK error regression. No runtime ACL policy or security assertion was weakened.

Added a bounded exact-artifact downloader with404-only retries, upload-ZIP/builder/sidecar hashes, bounded flat inventory and seven adversarial tests. The real prior Linux artifact passed this downloader locally. Authentication/network/integrity failures are not retried and raw download diagnostics/bodies are excluded from uploaded evidence. Full local tooling rerun passed75 tests after fixing Mac fixture paths to resolve the system temporary-directory symlink. Native rerun is required before acceptance.


Windows follow-up atdcbb3e8: anonymous identity and retained-control-handle regressions passed. One fixture still assumed an inherited ACE marker would survive protected-DACL normalization. Microsoft documents that protecting the input descriptor clears inherited markers. The test now separately rejects the real SDK inherited-ACE descriptor, observes the kernel normalization and rejects a persistent propagation-flag filesystem fixture. Production continues to require flags0; no ACL entry is ignored or permitted. Original CI47003528390/job143902346944 failure retained.


At e4d8d2f, the SDK inherited-marker rejection/normalization regression passed, but a propagation-flag object fixture was also normalized by Windows. Reworked the fixture strategy to independently inspect the actual stored SDDL for each ID/CI/OI/NP/IO flag on both directories and files: persistent flags must be denied; fully normalized private descriptors must satisfy strict validation. All original SDK flag rejection assertions remain. The invalid-object matrix now uses an additional SYSTEM ACE, which must always be rejected. Runtime policy is unchanged. Original run47004963623/job143907487333 failure retained.


The effective-user lookup explicitly rejects the well-known Anonymous Logon SID using `IsWellKnownSid(WinAnonymousSid)`. A queryable anonymous identity is not accepted as the authenticated audit owner, and cannot fall back to process authority. The native impersonation regression requires rejection before access; restored normal identity must still work. This tightens the authenticated-owner requirement without adding a dependency.


Atb988dc4, the invalid-object matrix, anonymous refusal and all other helper tests passed; the extended normalization observer encountered an empty DACL after an inapplicable ACE was removed. It now explicitly requires denial for absent/unexpected allow entries while preserving all SDK flag rejection and unchanged-object assertions. Added a separate fast native Windows helper preflight before the full workspace suite for earlier SDK feedback; full tests remain required. Original CI47006087479/job143911621982 log retained.

## Final Milestone8C and selected DX acceptance

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Native Windows helper13/storage3 and downloaded-binary enforcement passed; no ACL requirement was relaxed. Full counts91 Unix/87 Windows Rust and77 tooling, with five Windows POSIX-only skips. Policy inspector/explainer, tested examples and measured local baseline are included. All original failures remain recorded; contacts/legal/settings/authenticity gates remain pending. No release/signing/tag/deployment.

## Structured Doctor local implementation

The platform-engineering brief selected coherent incremental work; Doctor was the next P1 trust feature after existing Policy Explain. Four process tests failed on the original output path before implementation. The private CLI module now reports fixed-text findings, preserves safe legacy fields/errors, performs no external program execution or explicit network probing and retains mandatory runtime/audit startup/shutdown. Additional regressions exercise real malformed/insecure/full stores, denied config expansion, symlinks, nonexecuted external Git and an isolated example. Current local-only authorization prohibits source upload, so native acceptance is not inferred from prior CI. See the new platform-engineering report for final command evidence and exact uncommitted state.

Final local results:104 Rust tests/zero ignored and77 tooling tests/zero skipped, including optimized executable STDIO acceptance. Rust1.89 checks/tests, Linux/Windows target checks, Windows MSVC strict Clippy, Actionlint and strict cargo-audit passed. Read-only readiness still exits1; no gate was waived. A fresh internal source review found no Critical/Important defect and ran no additional suite; it is not independent security assurance. The20-sample warm benchmark measured Doctor median23.960ms/p9524.571ms on this Mac, including process spawn and mandatory audit writes; no controlled before/after performance conclusion is justified. Full evidence: ../ANVILYN_PLATFORM_ENGINEERING_REPORT.md. All new work remains local/uncommitted/unpushed.

## P1.2 bounded policy simulation

Preserved the existing Doctor increment, captured dirty-tree hashes and reran104 Rust/77 tooling tests before feature edits. No native Linux/Windows route was found; self-hosted runners0 and source uploads prohibited. Added the shared pure capability simulation API and strict bounded file/stdin owner CLI, tested examples and documentation. New native execution is blocked, not inferred from historical CI.

Fresh internal review exposed positional arrays accepted by Serde derived structs. Two independent regression tests reproduced exit0 before object-only deserialization fixed both, retaining duplicate-field rejection. Final124 Rust/zero ignored and77 tooling/zero skipped passed; fmt/check/all-target/strict Clippy/release/MSRV/target compilation/Actionlint/strict audit passed. A Mac harness denied network/writes/other-program execution while simulation succeeded; this is not a product sandbox. Readiness still exits1 for actual reporting/branch/notice gates. Exact evidence: ../ANVILYN_P1_2_NATIVE_VALIDATION_POLICY_SIMULATION_REPORT.md. Source remains uncommitted/unpushed.

## P1.3 local validation; native security acceptance BLOCKED

Captured current main9450d4f/33 dirty paths/empty index and confirmed all180 prior P1.2 inventory files matched before edits. Fresh pinned and Rust1.89 workspace suites each passed124 Rust tests/zero ignored;77 tooling tests/zero skipped, all required Cargo checks/release/foreign targets/Actionlint passed. Nine extra optimized-binary diagnostic and simulation contract cases passed; no product code/test/dependency or workflow rewrite. Fixed stale current push authorization in WORKFLOW_STRUCTURE and documented precise untested cases.

Fresh strict audit0.23.0/DB95ffa3a6 has zero advisories/warnings/ignores. Read-only readiness still exits1 for disabled private reporting, absent observed branch controls and two notice-text gaps. Native tools/apps were not found by bounded inventory, self-hosted runners0; source uploads forbidden. Current-source Linux/Windows/Windows ACL and hosted downloaded-binary execution are BLOCKED. The milestone is incomplete, despite successful local checks. Report: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. Nothing committed/pushed/uploaded/signed/tagged/published/deployed; no settings changed.

## P1.3 native execution authorization resumed

The owner now authorizes source commits/pushes to main, native Linux/Windows CI and failure fixes. This supersedes earlier local-only restrictions. Existing source is preserved. Publication, signing, tags, deployment and security-setting changes remain prohibited. Native acceptance is pending actual exact-source CI/security/downloaded-binary results in ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. No earlier blocked status is silently presented as a pass.

## P1.3 exact-source native acceptance

After explicit commit/push/native-CI approval, c38cb76c4b63ac017c1bb345848b1b13fd337b35 passed all three workflows: CI47024987582, Security47024987438, native47024990462. Actual counts123 Linux/115 Windows/124 Mac Rust, zero ignored;77 tooling run, five POSIX-only Windows skips. Native Windows helper13/storage3 and actual protected DACL/unchanged insecure stores passed. Downloaded clean-source Linux/Windows candidates passed integrity/CLI/MCP/confinement/audit/privacy/symlink/EOF. No implementation/workflow fix needed. Fresh advisory audit clean; readiness still fails for existing reporting/branch/two notice/human gates. No publication/signing/tag/deployment/settings changes. Evidence report: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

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
