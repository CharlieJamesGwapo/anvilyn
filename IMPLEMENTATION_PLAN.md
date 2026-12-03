# ANVILYN v0.1.0 Implementation Plan

> Current authorization, 2026-12-03: source commits/pushes to main, native CI and failure fixes are approved. Publishing, signing, tags and deployment remain prohibited. Exact acceptance evidence is in the 8C validation report.

**Goal:** Build a local, provider-independent, read-only MCP capability runtime.
**Spec:** docs/MASTER_BUILD_INSTRUCTIONS.md (user supplied; execution authorized).
**Architecture:** Eight acyclic workspace crates. Core owns configuration and lifecycle types; policy owns all project access; context and skills consume policy; storage persists audit metadata; audit redacts records; MCP composes services; CLI hosts lifecycle and owner-only installation. STDIO uses rmcp and diagnostics use stderr.
**Tech stack:** Rust stable, Tokio, rmcp, Clap, Serde, TOML, tracing. Dependency versions resolved against registry metadata and compiler before use.

## Constraints and decisions
- No AI keys, accounts, hosted services, arbitrary command tools, remote pushes or releases.
- All MCP operations pass one dispatcher for authorization and auditing. No MCP writes or install tool.
- Configuration can restrict the built-in read-only ceiling, never enable writes, shell or network.
- Owner CLI installation requires an explicit flag; Git installation additionally requires explicit network consent and a pinned revision. Skills are untrusted, never executed.
- Bounded file reads, traversal, search output, request inputs and audit queries. Hard exclusions cannot be removed by configuration.
- Canonical validation plus capability-relative opens; document residual OS/process isolation limits.
- Local audit records contain operation/status metadata, never raw arguments, file contents or environment values.
- Do not delete existing files. Keep all scratch/toolchain files under ignored work/.

## Review focus
1. Symlink swaps, absolute paths and parent components must not permit reads outside the root.
2. Excluded directories, nested secrets and disguised skill content must not leak in trees/search/errors.
3. Invalid/oversized inputs and audit failure must fail closed with structured errors.
4. Git must not run hooks, external diff/textconv, pagers or user aliases; bound output and duration.
5. Duplicate/invalid skills, interrupted installation and untrusted Git URLs must not overwrite existing work.

## Stages and verification
1. Foundation → workspace, CLI/config skeleton and strict defaults. Test CLI help/version, malformed/unknown/elevated TOML and root resolution.
2. Runtime → explicit lifecycle, service assembly, health and shutdown. Test init/error/shutdown and process termination.
3. MCP → rmcp STDIO, ten typed tools, resources/prompts. Test real JSON-RPC initialize, listing, invocation, invalid input, EOF.
4. Security → central allowlists, private-file exclusions, bounded capability access. Test traversal, symlink escape, secrets, explicit denials and no privilege elevation.
5. Context → manifests, tree/search/Git, bounded traversal. Test fixture projects, limits, ignored secrets and clean/dirty Git.
6. Skills → portable frontmatter, duplicates, inspection, local/Git install and update detection. Test real fixture installation, denials, dangerous instructions and no script execution.
7. Audit → private local persistence, redaction, invocation outcomes and query. Test success/deny/error records, invalid records and concurrency.
8. Release preparation → guides, CI matrix, release workflow/checklist and source archive. Run fmt/check/clippy/tests; compile available alternate targets; clearly mark native/client checks still unverified.

Each stage adds tests before implementation, records actual checks in TASKS.md, and ends with a milestone entry in docs/DEVELOPMENT_LOG.md. Final review rechecks security boundaries and resolves findings before delivery. No publish/push is authorized.


## Continuation — Milestone 8A: Local release acceptance

The owner selected continued release validation on 2026-12-03 after inspection confirmed M1–M8 were locally implemented. This continuation leaves the runtime and capability ceiling intact.

1. Reconfirm the clean baseline and existing test evidence. **Check:** all existing85 Cargo tests pass before edits.
2. Extract the artifact packaging implementation from the workflow into a version-controlled Python3.9+ standard-library tool. Package the built executable plus complete runtime guides and third-party notices; record revision, dirty-tree state and per-payload SHA-256. Reject missing/symbolic/nonregular inputs and preexisting output targets. **Check:** unit and CLI integration tests exercise valid archives, missing files, links, tampering and no-overwrite errors.
3. Add archive verification with strict allowed paths, bounded reads, duplicate/link rejection and manifest/checksum validation. Execution is owner-opt-in through --smoke; validate archive before extraction/execution. Retain generated verification directories rather than deleting audit/history. **Check:** malicious synthetic archives are rejected; the real optimized native artifact extracts and passes version/doctor/STDIO checks.
4. Make CI and the manual candidate-artifact workflow use the same tested tooling. **Check:** packaging tests and Actionlint pass; Linux/Windows source checks remain separate from native execution.
5. Test installed client connections in isolated fixture configurations without credentials or model/provider requests. Record exact client versions and achieved levels (configuration/connection/discovery/tool-call) separately. **Check:** actual process responses or packet metadata establish each claim; unavailable clients remain explicitly unverified.
6. Update TASKS.md, release checklist and guides with fresh evidence and outstanding external gates. Do not commit, push, publish, deploy or alter personal client configuration in this continuation.

**Architecture choice:** extend the existing workflow's standard-library Python packaging rather than add a runtime command/dependency or rewrite working Rust components. Both workflow and maintainers consume one script; Rust runtime Cargo checks continue unchanged. Native hosted CI on Linux/Windows and missing clients cannot be completed on this Mac without additional environments.


## Milestone 8B — Native Linux/Windows execution verification

1. Inspect source/task/evidence state and authorized environments. No Git remote exists; authenticated GitHub lookup found no ANVILYN-named owned repository. Ask for an existing repository/workflow while continuing local preparation. No push/upload of uncommitted source is authorized.
2. Add a dedicated ubuntu-latest/windows-latest workflow: full native Cargo/script checks and native build, upload the candidate, then a separate clean job downloads that exact artifact ID and verifies checksum, source SHA and executable behavior. Pin official actions and emit actual runner/image/job/run evidence.
3. Extend executable acceptance through an owner-invoked native harness: help/init/config, runtime lifecycle, MCP inspection/discovery/denial/confinement, audit, portable and Windows path cases, symlinks where permitted, Unix modes or Windows ACL observation. Missing/unsupported checks are explicit and cannot silently pass as executed.
4. Add meaningful unit/integration tests and run the harness on available macOS only as a local calibration, never as Linux/Windows evidence. Require GitHub-hosted runner metadata for native-attestation mode.
5. Review locked dependencies and maintainer readiness/signing/disclosure/license/funding; record facts and outstanding owner review rather than asserting approval.
6. Run Cargo formatting/check/lint/tests, Python tests, cross-target compilation and workflow lint as warranted by edits. Create ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md with actual results and blockers; update TASKS.md/CHANGELOG.md. Keep all changes local/uncommitted and leave native execution gates open until real runner evidence exists.


## Authorized source publication and hosted verification (2026-12-03)

The owner explicitly approved committing and pushing all project changes to `main` at CharlieJamesGwapo/anvilyn, dispatching native Linux/Windows verification, monitoring results and fixing failures. This supersedes the earlier local-only restrictions for source commits/pushes and internal CI verification artifacts. Public releases, package publication, signing and deployment remain unauthorized.

Create/review docs/WORKFLOW_STRUCTURE.md first; implement source/native/security/gated-preparation workflows; finish interrupted native-harness checks; resolve the actual YAML maintenance warning without ignores; run fresh local checks; commit all project source (excluding ignored tools, audit histories, environment files and output artifacts); push main; dispatch native CI; follow through to actual runner results and verified reports. Follow-up fixes/reports must also be committed/pushed to main.

## Milestone 8B acceptance (2026-12-03)

Actual clean-source Linux/Windows downloaded-artifact execution passed at `0a8edc056da440176b6ca9ec64971ffa237020b7` (native46971551807); source CI46971327139 and strict security46971327014 passed at that same revision. Implementation/runtime fixes, retained evidence, test counts and explicit remaining release blockers are recorded in ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md and TASKS.md. A report-only follow-up preserves that source-bound evidence; subsequent exact-revision runs retain their own candidate hashes.

Next: Milestone8C Windows audit DACL enforcement and maintainer readiness, then broader client acceptance. No public release/signing/deployment is implied.

## Milestone 8C — Windows audit enforcement and maintainer readiness (authorized)

Execute docs/superpowers/plans/2026-12-03-milestone-8c.md. Add atomic current-user-only Windows DACLs with handle-based revalidation and fail-closed legacy handling; preserve Unix behavior and the MCP capability ceiling. Prepare/test maintainer readiness with real settings and explicit human gates. The temporary local-only restriction has been superseded by owner approval to commit/push all changes and run native CI/fixes. Publication, signing and deployment remain prohibited.

Historical temporary8C restriction superseded the preceding commit/push instruction; a later explicit approval resumed source uploads and native execution. No remote settings changes were made. Baseline test-spec566ef52 retains separate red evidence; renewed approval enabled current-source native acceptance recorded below.

Local implementation, meaningful Windows/helper/storage/tool tests, MSRV checks and maintainer/roadmap documentation are prepared. Actual native acceptance status is recorded in the current 8C validation report. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md and TASKS.md. The platform-expansion request is satisfied by the source-backed P0–P4 roadmap and this selected P0 foundation; advanced subsystems and license changes are proposals, not parallel implementations.

## Next-generation developer experience

Execute docs/superpowers/plans/2026-12-03-nextgen-dx.md. The selected increment adds actual policy inspection/explanations, tested no-model onboarding, a compile-tested Rust example and measured local process baselines. Advanced feature proposals are staged in ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md and do not replace the fixed runtime ceiling. Current owner approval covers source pushes and native CI; publishing/signing/tags/deployment remain prohibited.

## Final Milestone8C and selected DX acceptance

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Native Windows helper13/storage3 and downloaded-binary enforcement passed; no ACL requirement was relaxed. Full counts91 Unix/87 Windows Rust and77 tooling, with five Windows POSIX-only skips. Policy inspector/explainer, tested examples and measured local baseline are included. All original failures remain recorded; contacts/legal/settings/authenticity gates remain pending. No release/signing/tag/deployment.

## Structured Doctor — selected P1 local milestone

Execute docs/superpowers/plans/2026-12-03-structured-doctor.md. The latest owner brief authorizes local changes/tests only and prohibits pushing, publishing, signing, tagging, deploying, distributing artifacts or changing repository/security settings. Preserve main9450d4f as the base, leave implementation uncommitted, verify historical CI through read-only lookups and report new native execution as blocked without an authorized environment. Existing Policy Explain is reused; simulation/graph/diff/replay/gateway/budget modules remain staged future work.

Local implementation and validation are complete:104 Rust/77 tooling tests passed on macOS, including real corrupt/insecure/capacity audit failures, safe diagnostics and the runnable example. Formatting/check/all-target/strict Clippy/release/MSRV/target compilation/Actionlint/strict advisory checks passed. Native current-source Linux/Windows acceptance remains blocked, and maintainer readiness remains failed for actual administrative/notice gates. See ANVILYN_PLATFORM_ENGINEERING_REPORT.md; do not treat this local increment as native release acceptance.

## P1.2 — native-route audit and bounded policy simulation

Execute docs/superpowers/plans/2026-12-03-p1-2-simulation.md. Preserve prior dirty Doctor work and rerun available native Mac validation before adding code. Reuse the existing pure policy evaluator for a bounded strict JSON capability list; input is not an executable workflow or approval assertion. Owner CLI dispatch must return before Runtime, retain confined file reading or bounded stdin, require a real config and never grant permissions. Native Linux/Windows current-source execution is BLOCKED without an authorized route; historical CI is not new evidence. Keep all changes local/uncommitted/unpushed. Final acceptance scope and current release gates belong in the required outputs P1.2 report.

## P1.3 — native validation and security acceptance

Preserve the existing dirty P1.1/P1.2 implementation and review actual source/reports before verification. Record deterministic inventories including current content, type, executable mode and link identity; compare with P1.2 instead of assuming equality. Run the required pinned Cargo/MSRV/tooling/Actionlint/strict fresh-advisory checks, safe optimized-binary contracts and read-only native-route/governance inspection. Retain original argv/exits/output and distinguish local execution, foreign compilation and hosted execution. No implementation rewrite or new dependency is justified without a verified defect.

Current-source Linux/Windows execution is BLOCKED: no authorized route was identified and external source uploads are prohibited. Historical green CI at9450d4f is not acceptance of this dirty tree. Update docs/WORKFLOW_STRUCTURE.md to remove stale push authorization; preserve actual workflow files. Required report: ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. P1.3 remains incomplete until both native execution gates pass; settings/legal/contact/signing approvals remain separate.

## P1.3 native execution authorization resumed

The owner now authorizes source commits/pushes to main, native Linux/Windows CI and failure fixes. This supersedes earlier local-only restrictions. Existing source is preserved. Publication, signing, tags, deployment and security-setting changes remain prohibited. Native acceptance is pending actual exact-source CI/security/downloaded-binary results in ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md. No earlier blocked status is silently presented as a pass.

## P1.3 accepted implementation and P1.4 recommendation

Implementation c38cb76c4b63ac017c1bb345848b1b13fd337b35 passed exact-revision CI47024987582, Security47024987438 and native47024990462. All original functionality remains intact; no CI code/workflow fix was needed. The report/evidence follow-up changes documentation only; final-main validation is recorded independently. P1.4: human maintainer/reporting/review-policy/license decisions and fresh intended-client acceptance; no stronger execution/approval engine or publication is implied. See ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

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
