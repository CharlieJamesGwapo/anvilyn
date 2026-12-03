# Changelog

## 0.1.0 — unreleased

### P1.9 private offline audit evidence verification

- Preserve the initial native Linux concurrency-test startup timeout; prepare independent test handles before hot writes and add forced startup refusal/no-mutation regression. Production deadlines/security remain unchanged.

- Add owner `audit verify` with explicit bounded active/recovery selections, real audit grant, existing private read-only handles and one shared lock; no discovery, runtime bootstrap or mutation.
- Separate strict selected-record validity from local raw snapshot/intent integrity. Reports contain ordinal counts and fixed findings, without labels, paths, digests or record contents; unavailable evidence never yields partial success.
- Add CLI/storage/schema/privacy/budget/ACL and native downloaded-binary independent verification, plus operating guidance and exact-source acceptance evidence. Native acceptance remains pending until recorded; human/client/release gates remain separate.

### P1.8 audit health and owner recovery

- Add owner audit health with existing-only private read handles, full bounded metadata-schema validation, capacity/lock/security findings and no automatic mutation.
- Add explicit consent/hash-bound audit recover: create-only private raw snapshot and intent, flush/readback and final validation before same-object reset, then a metadata-only recovery event. Retain all old/partial evidence; no cleanup, rollback or permission repair.
- Preserve normal append-only Windows handles and isolate owner access modes in the existing FFI helper. Add real CLI/storage/Windows/failure-boundary/native downloaded-binary tests and operational security guidance.
- Native engineering acceptance passed at 96a80bd; acceptance remains source-specific; historical client and pending human release decisions are separate. No publication/signing/tags/deployment/security-setting change.

### P1.7 task-focused context and receipts

- Add owner `context plan --task` and `context verify` with bounded deterministic literal selection, source line attribution, fixed reasons, explicit omission/budget flags and sanitized-source/excerpt/root hashes.
- Enforce current policy on all source reads and strict receipt decoding; preserve private audit, no-repair behavior, legacy context and the MCP capability ceiling. Completed freshness mismatches return structured output/exit1 without an invalid-input error.
- Charge partial/failed read and directory attempts to shared budgets; add fault regressions and native downloaded-binary independent hashes plus seven-operation/28-record audit-delta checks.
- Replace live capture cursor polling with handle metadata sizes and add regressions plus retained native comparison after the initial Windows full-help check failed; whole-output assertions remain mandatory.
- Add a context guide and synchronize onboarding/security/architecture documentation. Exact-source native acceptance passed at f87f2c4 and is recorded separately; historical clients, human release gates and the unexplained P1.6 Windows help finding retain their scope.

### P1.6 guided project understanding

- Add owner-only client preview for six TOML/JSON schemas with absolute executable/config argument binding, safe serialization and no runtime/audit/settings/client execution.
- Add onboard with actual Doctor lifecycle, effective capability decisions, safe findings and config-bound next steps; preserve empty restrictions, failure exit codes and audit history.
- Add a dependency-free project-understanding fixture, real MCP walkthrough and native downloaded-binary preview/readiness acceptance with mutation rejection.
- Reconcile current roadmap and onboarding/CLI/security/architecture/client docs; native/client/release claims remain evidence-scoped and human decisions pending.

P1.5 corrected-source native engineering accepted atc0388d9: Linux123/Windows115/macOS124 Rust,104 tooling (Windows5 POSIX skips), Windows ACL and downloaded-binary checks, strict advisory/notice gates passed. Scoped named-client evidence is partial; original failures/missing teardown records and blocked Cursor/Gemini are explicit. Maintainer/public-release human/admin/legal gates remain open.

P1.5: add a verification-only bounded allowlisted MCP metadata relay, real-server forwarding/cleanup and adversarial privacy regressions, current-client acceptance procedure and concrete maintainer handoff/tabletop. Candidate payloads include the two new guides. No runtime/permission/dependency change; human/admin/legal/publisher decisions remain pending. Current source/client/native results are recorded in ANVILYN_P1_5_CLIENT_MAINTAINER_ACCEPTANCE_REPORT.md.

P1.4 native acceptance passed at644f157 (CI47039767291, Security47039767263, native47039768850): Linux123/Windows115/macOS124 Rust,91 tooling with five explicit Windows POSIX skips; strict audit clean, notice gaps0. Human release gates remain open.

P1.4: close two winapi GNU0.4.0 technical notice-text gaps with checksum-matched published archives, complete original-member source equivalence and verbatim pinned upstream licenses. Preserve all95 prior raw blocks; strict notice validation rejects forged/dangling/corrupt text, preserves CRLF and fails on any remaining gap. Add an offline provenance verifier, adversarial tests, concrete pending maintainer decision worksheet and candidate payload provenance. Root MIT, runtime behavior and lockfile unchanged; human legal/reporting/branch/publisher/client gates remain open. Exact checks/native evidence: ANVILYN_P1_4_MAINTAINER_READINESS_REPORT.md.

P1.3 hosted acceptance completed atc38cb76: Linux123/Windows115/Mac124 Rust tests, zero ignored;77 tooling run with five explicit POSIX-only skips on Windows. Native Windows helper13/storage3, downloaded Linux/Windows integrity/execution/MCP/audit enforcement and strict advisory checks passed. Versioned runner/source/command/artifact evidence and the acceptance report are included. Maintainer/legal/notice/client/signing gates remain open; no release or settings change.

P1.3 local security validation (native acceptance BLOCKED):

- Preserve P1.1/P1.2 implementation; capture reproducible source inventories and fresh required checks, diagnostic/simulation security matrices and original command evidence.
- Fresh macOS checks:124 Rust/zero ignored,77 tooling/zero skipped; nine additional optimized-binary contracts. Required Cargo, MSRV, foreign-target checks, Actionlint and strict current-database audit passed; readiness still fails without waivers.
- Correct stale workflow push authority and document exact current native/approval/integration acceptance limits. No runtime dependency, permission, workflow or product-code change.
- Native Linux/Windows execution remains unaccepted without an authorized route. Existing governance/notice/human release gates remain open. See ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

P1.2 local additions (native Linux/Windows acceptance blocked):

- Add bounded nonexecuting `policy simulate` with strict object-only JSON, real-policy evaluation, safe decision/constraint reports and no runtime/audit initialization or grants.
- Add capability/denial/unsupported-approval, bounds, confinement, no-write/no-network and actual-example regressions; a reviewed positional-array schema defect was reproduced and fixed.
- Preserve all prior Doctor changes and no-upload/no-commit/no-push restrictions. Existing governance and two third-party notice-text blockers remain open.
- Post-review local validation:124 Rust tests and77 tooling tests passed; formatting/check/strict Clippy/release/MSRV/target compilation/Actionlint/strict advisory checks passed. Native execution and release governance remain separately blocked.

Current platform-engineering validation (local, uncommitted):104 Rust tests and77 tooling tests passed on macOS; formatting/check/all-target/strict Clippy/release/MSRV checks passed. Linux/Windows compilation and workflow lint passed; changed-source native execution remains blocked. Strict dependency audit is clean; two notice-text gaps and administrative/human release gates remain open. See ANVILYN_PLATFORM_ENGINEERING_REPORT.md. The earlier 8C local-incomplete notes below are historical and were followed by native acceptance recorded later in this file.

Milestone 8C local additions (native Windows acceptance incomplete):

- Protected current-user-only Windows audit DACL creation, strict retained-handle validation and revalidation before reads/appends; insecure existing stores are rejected without repair.
- Isolated Windows SDK helper, 14 Windows-only security/integration tests, stronger extracted-binary ACL and negative-store verification; application crates still forbid unsafe code.
- Dedicated MSRV CI profile/matrix, actual local Rust 1.89 checks, read-only maintainer-readiness tooling and adversarial tests.
- Windows security/migration documentation, threat model, governance/responsibility drafts and a source-backed P0–P4 Open-Source Excellence Roadmap.
- Two verified dependency notice supplements; two winapi GNU notice gaps and human legal/security/signing decisions remain open. Root MIT licensing is unchanged.
- Current source remains uncommitted/unpushed after the authorization change; current native Linux/Windows acceptance is not claimed.

Initial local-runtime release candidate:

- Verified native Linux/Windows downloaded-artifact execution, clean committed source, MCP/security/audit checks and hosted three-platform CI; source-bound evidence is in ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md.

- Eight-crate Rust workspace with a strict TOML configuration and CLI.
- Runtime lifecycle, current-process health and graceful hosting shutdown.
- Official `rmcp` STDIO server with ten typed read-only tools, one project context resource and one review prompt.
- Central capability allowlists, project-relative file access, sensitive-name exclusions and bounded traversal/read/query limits.
- Manifest inspection, directory tree, literal search and restricted Git status.
- Agent Skills discovery, metadata validation, duplicate detection, inspection and explicit owner installation paths.
- Local installation receipts, installed-file integrity checks and owner-selected source update comparisons; remote latest-version discovery is not provided.
- Private, bounded JSONL audit metadata with operation outcomes and structured error handling.
- Contributor/security guides, client configuration examples, native CI matrix and manual build-artifact workflow.
- Shared candidate packager/verifier with complete notices/guides, bounded archive validation, no-overwrite outputs and opt-in extracted-runtime acceptance.
- Actual version-scoped Codex/Claude/OpenCode local connection/discovery observations and tested OpenCode V1 configuration.

- Byte-preserving cross-platform checkouts and mandatory clean-source identity for hosted candidate acceptance.
- Bounded exact-ID artifact availability checks and mandatory Windows ACL observations with an explicit cold-start budget.
- Windows validation compares actual directory identity across verbatim path forms and preserves exact checksum fixture bytes.
- Windows Git subprocess paths are pinned relative to the canonical working directory; policy and metadata confinement remain enforced.
- Correct malformed-archive fixture construction for newer Python and Windows-only strict Clippy in shutdown handling.
- Native GitHub Actions acceptance, source/security/release workflow architecture and exact-revision preparation gates.
- Deserialize-only maintained safe-Rust YAML parser, removing the unmaintained unsafe-libyaml dependency; Rust minimum 1.89.

Earlier source commits/pushes and verification CI were authorized; the latest instruction keeps subsequent work local, uncommitted and unpushed. No public software release or remote deployment is implied by this entry. Verification evidence belongs in `TASKS.md` and `docs/DEVELOPMENT_LOG.md`.


### First 8C native execution findings (c34a58e)

Native run47002412095 retained two failures: Ubuntu artifact listing succeeded but its ZIP endpoint returned404; Windows storage ACL integration tests passed3/3, while helper tests passed9/11. Restrictive ACL fixture observation incorrectly depended on reopening the denied object; it now retains inspection/restore handles before mutation. Anonymous-user identity is now checked explicitly instead of assuming every anonymous logon token has an unqueryable SecurityAnonymous impersonation level; process identity fallback and access to the original private store remain forbidden. Added an actual invalid-SDDL SDK error regression. No runtime ACL policy or security assertion was weakened.

Added a bounded exact-artifact downloader with404-only retries, upload-ZIP/builder/sidecar hashes, bounded flat inventory and seven adversarial tests. The real prior Linux artifact passed this downloader locally. Authentication/network/integrity failures are not retried and raw download diagnostics/bodies are excluded from uploaded evidence. Full local tooling rerun passed75 tests after fixing Mac fixture paths to resolve the system temporary-directory symlink. Native rerun is required before acceptance.

### Next-generation DX increment

- Owner `security inspect` and `security explain OPERATION` use the same capability evaluator as actual authorization; fixed reasons are secret-safe and no runtime/audit state is created.
- Add a tested no-model tutorial, compile-tested Rust policy example, current CLI reference and staged next-generation release plan.
- Add a synthetic local process-latency benchmark with raw samples, exact binary digest, no timing threshold and explicit unmeasured metrics. No new runtime dependency or authority.

## Final Milestone8C and selected DX acceptance

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Native Windows helper13/storage3 and downloaded-binary enforcement passed; no ACL requirement was relaxed. Full counts91 Unix/87 Windows Rust and77 tooling, with five Windows POSIX-only skips. Policy inspector/explainer, tested examples and measured local baseline are included. All original failures remain recorded; contacts/legal/settings/authenticity gates remain pending. No release/signing/tag/deployment.

## Local structured-Doctor continuation — uncommitted

- Add safe PASS/WARN/FAIL findings, remedies, actual policy/tool counts, optional Git candidate presence and explicitly unassessed integrations.
- Preserve existing success fields and stderr error codes; failed diagnoses additionally return structured stdout reports.
- Treat failed shutdown audit persistence as unhealthy readiness, preserving fail-closed storage and history.
- Add real CLI/filesystem regressions and an isolated offline walkthrough. No new dependencies, MCP tools or permission grants.
- Current changes are local; prior hosted acceptance is historical, and changed-source native Linux/Windows execution remains blocked by the no-upload restriction.

## P1.3 native execution authorization resumed

The owner now authorizes source commits/pushes to main, native Linux/Windows CI and failure fixes. This supersedes earlier local-only restrictions. Existing source is preserved. Publication, signing, tags, deployment and security-setting changes remain prohibited. Native acceptance is pending actual exact-source CI/security/downloaded-binary results in ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. No earlier blocked status is silently presented as a pass.

P1.4 native Windows fixture correction: replace unnecessary synthetic offline lock generation after its20-second setup timeout with a fixed dependency-free LF lockfile; retain real locked/offline metadata and every source-security assertion. Add a failing-then-passing fixture regression. Original Windows failure remains recorded; corrected-source native acceptance is recorded above.

P1.5 client calibration: retain actual Codex resource handshake failures from a shared exclusive observation file; add per-transport exclusive log directories and real-server/history regressions. Claude discovery/runtime-stop audit is observed, but its relay exit remains unverified; no claim is promoted from health exit0 alone.

P1.5 additional client availability: Gemini CLI0.72.0 workspace bootstrap/version/help verified, but actual health probes were blocked by default folder trust; no security settings/auth/grants changed. Test-tool npm audit clean for declared tree; optional keytar deprecation remains an explicit unresolved tooling maintenance note. Production dependencies unchanged.
