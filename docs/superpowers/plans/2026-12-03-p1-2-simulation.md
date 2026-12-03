# P1.2 bounded policy simulation implementation plan

> **For agentic workers:** Use superpowers:executing-plans inline; one final fresh read-only review. No commits or cleanup: the owner's explicit local-only/preserve-work instructions override those skill steps.

**Goal:** Preserve and revalidate Doctor, then evaluate bounded declarative capability requests without executing actions or modifying project state.

**Architecture:** Add typed strict request/report structures to anvilyn-policy, with Policy::simulate reusing explain_capability (the same evaluator used by authorize). Add owner-only `policy simulate <workflow>` dispatch before Runtime construction. A relative workflow file uses existing confined/no-follow Policy::read_bytes; `-` accepts bounded stdin for a policy with file reads disabled. Require a real valid configuration rather than implicit defaults. Reports are capability gates only, never resource/runtime/approval guarantees.

**Tech Stack:** Existing Rust1.89 APIs, serde in policy, serde_json in CLI. No new dependency or unsafe code.

**Spec:** Owner's 2026-12-03 P1.2 native validation and bounded policy simulation brief; prior structured Doctor report. This plan records the implementation design within the already-authorized scoped milestone.

## Global constraints

- Keep existing main9450d4f dirty work; no reset/clean/stash/discard, commit, push, external source upload, settings changes, publication/signing/tag/deployment.
- Before feature edits, preserve starting status/hashes, rerun Doctor/full available Mac suites, inspect legitimate native routes. Unavailable native Linux/Windows stays BLOCKED; old green CI is historical only.
- Input JSON schema1: `{"schema_version":1,"steps":[{"capability":"project_inspect"}]}`. Deny unknown/duplicate fields, unsupported schema, zero or >128 steps, names outside1–64 ASCII lowercase/underscore bytes. Preserve order/duplicates as requested steps.
- Limit workflow input to64KiB, plus configured file-read bound for a file. Relative file paths retain existing project confinement/exclusions/no-follow checks; stdin does not read a project file. No tool arguments, executable commands, URLs, variables, approval assertions, imports or dependency fetching.
- No runtime/audit/tool/MCP/Git invocation, network probe, grants or config repair. Output contains fixed explanations and known capability names only; unknown input is null plus a fixed denial code.
- Approval engine is absent: supported read-only operations require no approval; unsupported operations are denied, never upgradeable by claimed approval. Report actual approval model as not_implemented, no grants, approval_required count0; unknown approval_required=null.
- Exit0 if all capability gates allow; exit1 for any denied gate or malformed/config/file errors; denied plans print report then existing safe permission_denied stderr. Clap syntax exit2. Allowed simulation is explicitly not execution authorization.
- Report only safe policy constraints/limits, no root/config/workflow paths, project fields, environment, exclusion strings or arbitrary capability text.

## Review focus

- Oversized/malformed/deep/duplicate/unknown-field requests must fail before evaluation, with safe errors and unchanged files.
- Narrowed grants/file_read/Git switches must dominate requests; approval claims and unknown operations cannot escalate.
- File links/FIFOs/traversal/excluded secrets must fail through the existing reader. No audit store is created, consulted or repaired.
- Missing config must fail; omitted config must not fall back to a broad default in simulation.
- Successful schema/exit/report must remain stable; unknown input must not echo sensitive content. Explicit network requests are absent; owner-selected mounts can still cause OS network I/O.

## Task1 — pure request and decision model

Create crates/anvilyn-policy/src/simulation.rs and tests/simulation.rs; export types/module from lib.rs.

Interface: `SimulationRequest { schema_version:u32, steps:Vec<SimulationStep> }`, `SimulationStep { capability:String }`, strict Deserialize. `Policy::simulate(&SimulationRequest) -> Result<SimulationReport>` validates complete input before building safe serializable results. Report includes schema1/simulation=true/scope, ordered decisions/index/known capability or null, same CapabilityDecision, missing permissions, approval semantics, numeric summary and safe constraints/not_assessed. No I/O in simulate.

- [x] Write API regressions for known allowed/denied/unknown, gate precedence, unsupported approval model and bounds. Observe missing API red, implement then green.
- [x] Run all policy tests and record exact evidence.

## Task2 — owner CLI and real security tests

Create crates/anvilyn-cli/src/simulation.rs and tests/simulation.rs; modify main.rs.

Interface: CLI module `run(config_path:Option<&Path>, workflow:&str) -> Result<SimulationReport>`; read strict config, construct Policy, bounded file/stdin input, deserialize with safe errors, evaluate. Dispatch prints report before denied Error; never constructs Runtime.

- [x] Write real process tests first (missing command RED), then implement dispatch/loader.
- [x] Exercise input/schema/byte/step bounds, file-read disabled via stdin, denial exits, secret redaction, real no-write tree snapshots, invalid/missing policies, links/FIFO/traversal, unchanged corrupt audit, repeatable JSON, no executable/MCP launch.
- [x] Where supported, run CLI with OS-denied network/writes/child execution and distinguish this test harness from a product sandbox.

## Task3 — docs, examples, source-bound validation

Create docs/POLICY_SIMULATION.md and examples/policy-simulation/{README.md,anvilyn.toml,workflow.json}; update CLI/config/security/onboarding/architecture/tasks/changelog/plans and package payload inventory.

- [x] Test actual example files, document inspection/simulation/authorization/execution/approval distinctions, exit codes, constraints and troubleshooting.
- [x] Full local Cargo fmt/check/all-target/strict Clippy/tests/release/tooling, Rust1.89 check/tests, Linux/Windows target checks and Actionlint. Save actual argv/exit/log/counts and original failures.
- [x] Fresh strict audit/notice inventory/read-only governance snapshot, no gate suppression or settings edits.
- [x] Fresh internal reviewer; fix Important/Critical defects with regression evidence; no claims of external assurance.
- [x] Required outputs/ANVILYN_P1_2_NATIVE_VALIDATION_POLICY_SIMULATION_REPORT.md records source identity/status/files, actual tests, precise platform labels, CI references, limits, gates and next task. Native unavailable stays incomplete; no source upload.

## Final disposition

Available validation is complete:124 Rust/zero ignored,77 tooling/zero skipped on Mac; strict Cargo/MSRV/release/foreign-target/Actionlint/audit checks passed. Native-current-source Linux/Windows execution remains BLOCKED, not accepted. This plan records checking and reporting that limitation, not completing unavailable runs. No commit, upload or settings mutation occurred.
