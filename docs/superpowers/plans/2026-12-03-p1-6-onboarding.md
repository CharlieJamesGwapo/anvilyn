# P1.6 Guided Project Onboarding Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Give a developer a tested project-understanding workflow with safe client configuration previews and actionable local readiness.

**Architecture:** Add small CLI-only onboarding and preview modules. Reuse existing configuration loading, policy decisions, Doctor lifecycle and actual MCP/runtime tests. No execution authority or dependency changes.

**Tech Stack:** Rust1.89+, clap, serde_json, toml; existing standard-library Python candidate validation.

**Spec:** docs/superpowers/specs/2026-12-03-p1-6-onboarding-design.md

## Global Constraints

- Preserve all existing work and fixed read-only MCP ceiling; unsafe_code stays forbid.
- No new dependencies, personal settings writes, network/client/model calls, permission repairs or trust overrides.
- Preview performs no runtime/audit initialization; onboard explicitly performs Doctor lifecycle/audit.
- Real configuration required; sanitized errors, stdout MCP protocol cleanliness and fail-closed storage retained.
- Main commits/push/native CI authorized; no publishing/signing/tags/deploy/settings changes. Retain work/evidence; delete nothing.

## Review Focus

- Space/Unicode/quote/backslash paths must serialize into independent executable/argument entries.
- Narrow roots and explicit configuration outside cwd must launch the same intended configuration.
- Invalid or missing policy/configuration must not create audit state or echo sensitive text.
- Empty/disabled grants and corrupt audit history must remain restricted, actionable and unmodified.
- Client schema examples are previews, not fresh named-client acceptance; client trust defaults remain unchanged.

### Task 1: Safe client previews

**Files:** Create crates/anvilyn-cli/src/client_preview.rs and tests/onboarding.rs; modify src/main.rs.
**Interfaces:** preview(config_path: Option<&Path>, client: &str) -> anvilyn_core::Result<Value>; command `client preview CLIENT` prints the normal JSON envelope.
- [x] Write process tests for six native schemas/absolute arguments, no audit/settings mutation, unknown client, missing/malformed config, policy rejection and linked config.
- [x] Run `work/cargo test -p anvilyn-cli --test onboarding`; preserve expected missing-command failures.
- [x] Implement preview validation and serialization using current executable, Config::load and Policy::new; no runtime or client execution.
- [x] Run focused tests plus full workspace tests; expected exit0.

### Task 2: Readiness and project walkthrough

**Files:** Create src/onboarding.rs, examples/project-understanding/{README.md,anvilyn.toml,package.json,src/index.js}; extend tests/onboarding.rs and tests/cli.rs; add Doctor capability_decisions field.
**Interfaces:** onboarding::diagnose(config_path: Option<&Path>) -> doctor::Diagnosis; `onboard` prints version1 envelope and preserves Doctor failure. Consumes Task1 preview command in next-step argument arrays.
- [x] Add failing process tests for effective decisions/next steps, warnings, failed config/policy/audit, no repair/secret echo and explicit config roots.
- [x] Add real MCP fixture test for nine-tool discovery, inspection/context, denied traversal, redaction/audit/EOF; run it before adding fixture to preserve expected missing fixture failure.
- [x] Implement additive Doctor decisions and onboarding envelope; create synthetic project; retain existing Doctor semantics.
- [x] Run CLI tests/full workspace and tooling suites; expected exit0 with all real cases executed.

### Task 3: Documentation, candidate acceptance and native proof

**Files:** docs/ONBOARDING.md, README.md, ROADMAP.md, TASKS.md, IMPLEMENTATION_PLAN.md, CHANGELOG.md, relevant CLI/Doctor/security/architecture/client/workflow/install docs; scripts/release.py, scripts/native_validation.py, tooling tests; P1.6 report.
**Interfaces:** Candidate payload includes the guide/four fixture files within unchanged64-member bound. Native acceptance executes extracted-binary onboard/preview, retains observations, rejects a preview that mutates its project state.
- [x] Add and run failing packaging/native acceptance regressions, then implement bounded acceptance/payload additions.
- [x] Update current docs/roadmap and scope historical clients honestly; no invented human approval.
- [x] Run Cargo fmt/check/all-target/strict Clippy/tests/release, tooling, Rust1.89, Actionlint, strict current audit/notice checks. Preserve commands/exits/counts.
- [x] Obtain one fresh whole-change code review; reproduce/fix legitimate findings and rerun affected/full checks.
- [x] Commit unsigned/push main, dispatch native Linux/Windows, monitor CI/security/native, fix genuine failures and preserve their evidence.
- [x] Record source/hash/runner/command/count/skip/client/security/readiness gates in report; push docs/evidence and verify final main separately. Deliver final report under outputs with exact final-SHA proof and clean/synced Git status.
