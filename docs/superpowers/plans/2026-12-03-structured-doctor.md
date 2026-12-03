# Structured offline Doctor implementation plan

> **For agentic workers:** Use superpowers:executing-plans task by task; no delegation is needed for this coupled CLI increment. Checkboxes track implementation and verification.

**Goal:** Explain actual local readiness with PASS/WARN/FAIL findings and safe remedies while preserving existing permission and audit enforcement.

**Architecture:** Add a private CLI `doctor` module using existing configuration, Policy, Runtime and trusted Git resolution APIs. Doctor handles failed configuration before the normal CLI early return, emits one structured stdout report, then preserves the existing safe stderr error/exit1. Existing successful top-level fields stay compatible. Real runtime initialization/shutdown remains mandatory; configuration/ACLs are never repaired.

**Tech stack:** Existing Rust1.89-compatible workspace APIs and serde_json; no new dependency or unsafe code.

**Spec:** Owner's 2026-12-03 platform-engineering brief, sections2/3F/5/6/10/11; existing next-generation release plan N2. Implementation decision: Doctor is the next coherent P1 milestone; existing Policy Explain is reused, while workflow/simulation/graph/replay/gateway/budget subsystems remain deferred.

## Constraints

- Work on current main9450d4f without commits, pushes, signing, tags, publication, distribution, deployment or repository settings changes.
- Preserve the10-tool read-only ceiling, strict config/root checks, Windows helper boundary, fixed audit schema and MCP stdout cleanliness.
- No network probe, Git execution, Rust/tool installation, config edit, permission repair or new runtime dependency.
- Doctor still initializes private audit storage and records runtime startup/shutdown, as before; disclose this existing side effect.
- Read-only GitHub queries may verify existing CI/governance. Native execution for changed source is blocked unless an authorized local native environment exists; cross-compilation is not execution.

## Review focus

- Malformed/oversized/symbolic configuration must fail without echoing path/content or creating audit state.
- Failed policy construction must not initialize audit storage or grant a capability.
- Corrupt/insecure/full audit stores must remain fail-closed, unmodified by repair; shutdown failure must never report ready.
- Optional missing Git must warn, while owner-disabled/ungranted Git must not trigger execution or a false failure.
- PASS findings describe the performed check; named-client connectivity, advisories, OS sandboxing and resource budgets must not be invented.

## Task1: structured diagnosis and compatibility

Files: create crates/anvilyn-cli/src/doctor.rs and crates/anvilyn-cli/tests/doctor.rs; modify crates/anvilyn-cli/src/main.rs.

Interface: `doctor::diagnose(config: anvilyn_core::Result<Config>) -> Diagnosis`, with `report: serde_json::Value` and `failure: Option<Error>`. Report schema1 keeps health/configuration/policy/audit/mcp_tools/git_inspection success fields and adds scope, platform, findings, summary and not_assessed. Each finding has fixed id/status/severity/description/why/remediation/user_action_required, with no caller data. Exit0 for completed diagnostics with PASS/WARN; exit1 for FAIL plus the existing safe error on stderr; argument errors remain2.

- [x] Write process tests that fail because current Doctor lacks structured success/failure output. Pin legacy fields, invalid config/policy, no audit on early failures, redaction and config preservation.
- [x] Implement fixed finding/status aggregation, policy construction, trusted Git candidate discovery without execution, actual runtime initialization and shutdown.
- [x] Add real filesystem tests for corrupt/insecure audit refusal and a capacity fixture allowing startup but refusing shutdown; assert ready=false and preservation of existing history.
- [x] Verify known restricted policy remains restricted; unavailable optional Git is WARN; existing MCP/CLI tests stay green.

## Task2: documentation and source-bound validation

Files: docs/DOCTOR.md, CLI/architecture/security/install guides, README, TASKS, CHANGELOG, IMPLEMENTATION_PLAN, current next-generation plan, a new platform-engineering report and local evidence.

- [x] Document findings, compatibility/exit semantics, existing audit writes, boundaries, remediation and no automatic repair.
- [x] Record feature inventory with IMPLEMENTED AND TESTED / IMPLEMENTED, PARTIALLY VERIFIED / DOCUMENTED ONLY / DEFERRED / BLOCKED labels.
- [x] Run full fmt/check/all-target/strict Clippy/Rust tests/release/tooling/MSRV, Linux/Windows compile checks and workflow lint. Preserve commands, exits and original failures.
- [x] Run current strict dependency audit/notice inventory and read-only maintainer snapshot; preserve real human blockers.
- [x] Verify new optimized binary/STDIO on the local Mac; do not upload/distribute artifacts. Record changed-source native Linux/Windows as blocked, historical CI as historical.
- [x] Finish with exact branch/base commit/dirty status, changed files, real counts, limits and next recommended milestone. Do not commit or push.

## Final disposition

Local implementation and planned available validation completed;104 Rust and77 tooling tests passed. Current-source native Linux/Windows execution is BLOCKED, not accepted. Full evidence, feature labels and unresolved maintainer gates are in ANVILYN_PLATFORM_ENGINEERING_REPORT.md. No commits, source uploads, distribution or settings changes occurred.
