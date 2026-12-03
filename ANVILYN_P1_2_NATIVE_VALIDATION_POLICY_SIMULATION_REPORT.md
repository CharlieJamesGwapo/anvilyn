> Historical P1.2 local checkpoint before source-upload authorization resumed. Its statements about uncommitted work describe that observation. Current native acceptance: ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

# ANVILYN P1.2 native validation and bounded policy simulation report

Date:2026-12-03, Asia/Manila. Repository: https://github.com/CharlieJamesGwapo/anvilyn.

## Outcome and source identity

Bounded capability policy simulation is IMPLEMENTED AND LOCALLY VERIFIED. Existing Doctor functionality remains intact and was revalidated before feature changes. Current-source native Linux/Windows execution remains BLOCKED/NOT VERIFIED; this milestone does not have full native acceptance. No old green CI run is presented as new-source proof.

- Starting and final branch: `main`.
- Starting/final HEAD and final remote main: `9450d4feb68bae99f17836f4b5fdf40ac89729ec`. Read-only remote lookup exited0. There is no new commit SHA for these changes.
- Starting tree:20 modified/new paths, including the prior uncommitted Doctor increment; empty index. Final tree:33 modified/new paths; empty index. Exact status is retained below and in `work/p1-2-validation/final-git.json`.
- Preserved starting tree file membership, including all existing uncommitted work. Doctor source/tests/example/guide/previous report, Cargo.toml and Cargo.lock were verified byte-for-byte unchanged against the captured starting hashes. Existing main.rs still contains the Doctor dispatch plus the new simulation branch.
- Final local manifest SHA256: `d998da89857d5b5a35eb4f70651b6692044062e73fa1f094ac80049d11510df6`. Algorithm: SHA256 of sorted per-file path/hash records encoded as canonical compact JSON with sorted keys. Full per-file records: `work/p1-2-validation/final-source.json`. Scope includes tracked and nonignored untracked regular source/docs/examples, excludes ignored work/outputs. This identifies dirty source; HEAD alone does not.
- Optimized binary SHA256: `d8694de0ef7fa113b0c0692bcf37c4bce15f830579530d3283bd1cf7144abe92`. Local executable smoke results are source-scoped, not a signed artifact or public distribution.

All work remains local, unstaged, uncommitted and unpushed. No reset/clean/stash/discard, source upload, commit, push, workflow dispatch, repository/security/branch setting mutation, publication, release, signing, tag or deployment occurred. Temporary local fixtures/package smoke tests are not externally distributed artifacts.

## Phase1/2: preserved Doctor validation and native routes

Read the prior platform-engineering report, actual Doctor module/process tests/example, CLI dispatch, configuration/policy, runtime/audit boundaries and CI/native/MSRV/security workflows. Captured exact starting status and per-file hashes before adding code: `starting-state.json`.

Before feature edits, `python3 scripts/ci_checks.py --profile native --cargo "$PWD/work/cargo" --evidence work/p1-2-validation/doctor-baseline/checks.json` exited0 on this real Mac:104 Rust tests/zero ignored,77 tooling/zero skipped. Formatting, workspace/all-target check, strict Clippy and optimized build also exited0. These are actual fresh baseline executions, not prior-report assumptions.

Doctor coverage retained and rerun: valid initialization/shutdown and JSON/exit compatibility; malformed/private-token config; zero grants; invalid glob/policy; corrupt/insecure audit preservation; capacity allowing startup but failing shutdown; no Git candidate execution/environment echo; symlink config refusal; escalated/out-of-bounds config refusal; actual onboarding example. Two Doctor unit cases also passed. The missing optional Git case is Windows-only and NOT VERIFIED natively here. Named client/integration readiness remains explicitly not assessed by Doctor. No new integration was fabricated.

### Native Linux results

**BLOCKED / NOT VERIFIED** for execution of current source. Bounded environment inventory found no docker, podman, qemu-system-x86_64, multipass, limactl, colima, prlctl, vmrun, VBoxManage or pwsh on PATH, and no matching Docker/UTM/Parallels/VMware/VirtualBox/OrbStack application under /Applications. This does not prove no VM exists anywhere; no usable authorized route was identified. GitHub runners GET exited0 and reported total_count0 self-hosted runners. Hosted runners require uploading the changed source, which is expressly prohibited.

**CROSS-COMPILED ONLY**: Linux GNU all-target/all-feature Cargo check exited0 after the schema fix. This is compilation/type checking, not a native build/test/binary execution claim. No Linux test count is reported for current source.

### Native Windows results

**BLOCKED / NOT VERIFIED** for current-source native Doctor/simulation/ACL execution for the same authorization/environment limitation. No Windows runner/image/command exits/test counts can be truthfully supplied for these changes.

**CROSS-COMPILED ONLY**: Windows MSVC strict Clippy/all-target/all-feature checks, GNU all-target check and Rust1.89 MSVC all-target check exited0 after the fix. Existing Windows-only Doctor missing-Git and Windows SDK/storage ACL suites are compiled but have not run for this current source. Mac success is not Windows security evidence.

### macOS results

**NATIVE EXECUTION VERIFIED / LOCALLY VERIFIED**: macOS15.5 arm64. Actual compiler output: `rustc 1.100.1 (20ddd0171 2026-11-25)`; MSRV `rustc 1.89.0 (29483883e 2025-08-04)`. Python3.9.6. Post-review workspace tests124 passed,0 ignored; tooling77 passed,0 skipped. MSRV independently passed124,0 ignored. Doctest invocations passed with zero cases, not invented documentation-test coverage. The actual example files are exercised by a process test.

## Policy simulation architecture and behavior

Owner command: `anvilyn policy simulate workflow.json --json`, or `-` for bounded stdin. Real valid --config or ./anvilyn.toml is required; simulation alone does not synthesize default grants. A relative request file is read using the existing Policy capability-relative/no-follow/nonblocking/regular-file reader, preserving file_read, path/exclusion and configured byte restrictions. Stdin allows evaluating a file_read=false policy without opening a workflow file.

Strict schema1 is `{"schema_version":1,"steps":[{"capability":"project_inspect"}]}`. Input is at most64KiB;1–128 steps;1–64 lowercase ASCII/underscore bytes per name. Root and each step must be JSON objects. Unknown/duplicate fields, invalid schema/types, extra/trailing/deep JSON, arguments/commands/imports/URLs/approval assertions fail closed. Ordered steps and repeated requests are retained; they do not express workflow dependencies.

`Policy::simulate(&SimulationRequest) -> Result<SimulationReport>` validates the entire typed request before building decisions through the same `explain_capability` used by actual `authorize`. It is a pure method with no I/O. CLI dispatch occurs before Runtime creation. No separate authorization rules engine or new dependency/unsafe code is introduced. Manifests/lockfile remain unchanged.

Schema1 output explicitly labels simulation=true/scope=capability_gate_only. Each step reports index, known capability name (unknown=null), allowed/denied, the actual fixed authorization code/explanation, missing_permissions and fixed remediation. Safe constraints contain the relevant flags/numeric limits and exclusion count, not root/project/config paths or exclusion strings. Arbitrary capability values, workflow bodies and environment values are never echoed.

There is no approval engine or supported sensitive execution capability. The honest result is approval_model=not_implemented, approval_granted=false, summary.approval_required0; known read-only operations have approval_required=false, unknown operations null. Unsupported write/shell/network actions are denied, never represented as approval-required or enabled by a claimed approval. A request field claiming approval is rejected. A genuine approval-required execution scenario cannot be tested until identity, exact-operation approval binding, expiry/revocation and execution enforcement exist.

Exit0 means all simulated capability gates allowed. Exit1 with a report means at least one denied gate, followed by the existing safe permission_denied stderr error. Invalid input/config/read errors exit1 without partial decisions, with safe stderr codes. CLI argument misuse remains2. JSON parsing success is not process success. Default output is pretty JSON; --json is compact. Repeated identical input/config produced byte-identical output.

Simulation is not policy inspection, actual authorization, runtime execution or human approval. Inspection explains gates; simulation evaluates a bounded list; actual invocation must reauthorize and validate arguments/resources/audit/integrations; approval is not implemented. No simulated allow guarantees real success, future policy authority or connected MCP clients. Resource paths/arguments, audit readiness, executable availability, dependency ordering and integrations remain explicitly not_assessed.

## Security tests and reviewed defect

Twenty new Rust cases executed:four policy API cases and sixteen CLI/process cases. They cover literal gate decisions plus authorize parity across every known capability and read/Git switches; known grants versus unknown operations; unsupported sensitive operations without invented approvals; schema/name/step bounds;64KiB/128-step exact boundaries; missing config without fallback; malformed/conflicting/escalated policies; strict fields/duplicate keys/claimed approval/commands/URLs; output redaction; stdin with disabled reads; stable JSON/exits; unchanged files and existing corrupt audit; traversal/absolute/Windows-style paths/exclusions/read limits; external symlink denial; FIFO rejection without waiting; actual example; object-only root and step.

The macOS process harness ran the binary with OS-denied network, filesystem writes, forks and other executable paths, and simulation still succeeded. It used the real parser/policy/file input; no mocked tool/MCP/network response was substituted. No Runtime/audit/tool execution occurs. This harness is test infrastructure, not an ANVILYN OS sandbox. OS read access metadata and operator stdout redirection are outside the promise of no explicit project mutations. Owner-selected network mounts can cause OS network I/O even without an application network request; use local roots/PATH/input for offline requirements.

Initial two process tests failed exit101 because the policy command was absent, then passed after implementation. Original logs/exits: `initial-red.*`, `initial-green.*`. Additional successful regression outputs remain separately recorded; not every existing-enforcement regression is falsely claimed to have its own red phase.

Fresh internal review found one Important defect: derived Serde structs accepted positional arrays as well as maps. Reviewer demonstrated `[1,[["project_inspect"]]]` producing an allowed result. Two independent root-array/step-array tests reproduced exit0 instead of1 (red exit101). The object-only visitor now requires a map at each boundary and delegates those maps to strict field deserialization, retaining unknown/duplicate-key rejection. This matches the documented [Serde struct map/sequence model](https://serde.rs/deserialize-struct.html). Both tests and the complete post-fix suite passed; evidence `array-schema-red.*`, `array-schema-green.*`, `post-review-local/`, `post-review-checks/`. It was a schema-correctness defect; no capability ceiling was weakened to fix it.

Reviewer inspected the actual code/docs/loader/evaluator and ran that malformed-input probe, not a full independent suite. No Critical or Minor findings; Important fixed with red→green tests. Reviewer declined native Linux/Windows judgment; disposition is BLOCKED. Internal review is not external security assurance, and no second review or legal approval is claimed.

## Commands and results after the fix

Outer runner `python3 work/p1-2-validation/run_post_review_checks.py` exited0. Full argv, durations, exits, counts and original output: `post-review-local/checks.json`/sibling logs and `post-review-checks/checks.json`/sibling logs. work/cargo selects project-local Rust/Cargo homes. All rows below actually ran after the schema fix.

| Command | Result |
| --- | --- |
| `work/cargo fmt --all -- --check` | exit0 |
| `work/cargo check --workspace --locked` | exit0 |
| `work/cargo check --workspace --all-targets --all-features --locked` | exit0 |
| `work/cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit0 |
| `work/cargo test --workspace --locked` | exit0;124 passed,0 ignored |
| `work/cargo build --release --locked -p anvilyn-cli` | exit0 |
| `/Library/Developer/CommandLineTools/usr/bin/python3 -m unittest discover -s scripts/tests -v` | exit0;77 passed,0 skipped |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked` | exit0 |
| `work/cargo +1.89.0 test --workspace --locked` | exit0;124 passed,0 ignored |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-unknown-linux-gnu` | exit0 |
| `work/cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` | exit0 |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-gnu` | exit0 |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc` | exit0 |
| `work/release-tools/actionlint -color` | exit0 |

The 124 primary/MSRV totals are separate reruns, not additive unique tests. No test was ignored or security restriction suppressed. Feature/API tests are included in124. The Python suite includes actual optimized extracted-binary integrity/startup/Doctor/MCP STDIO discovery/invocation/denial/confinement/redaction/EOF acceptance on this Mac, plus secure package roundtrip and tooling regressions. Windows/native-only behavior is not inferred from those tests.

Extra optimized-binary example smoke: allowed file exit0, denied stdin exit1, positional array exit1; all input files and directory membership unchanged, no audit created. `optimized-example.json` retains exact commands/stdout/stderr/hash. Release payload inventory now includes the simulation guide, troubleshooting and actual example files; no public candidate was uploaded or distributed. Named clients were not newly tested. Existing version-scoped Codex/Claude/OpenCode observations remain historical; Cursor/Gemini and universal client compatibility are NOT VERIFIED.

## Dependency, notices and governance audit

Fresh advisory DB clone exited0. cargo-audit0.23.0 strict `audit --db work/p1-2-validation/advisory-db --file Cargo.lock --no-fetch --json --deny warnings` exited0 at DB95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b:167 lock packages,1596 database advisories, zero vulnerabilities, warnings{}, ignorelist[]. No finding was downgraded/ignored. This is known-advisory checking, not proof of dependency safety. `security-checks.json` records actual absolute argv and exits; `audit.stdout`/stderr preserve original output.

Fresh `work/cargo metadata --format-version 1 --locked --offline` and notice inventory exited0.158 registry rows match; nine workspace packages remain. Legal approval=false and two collected-text gaps persist: winapi-i686-pc-windows-gnu 0.4.0 and winapi-x86_64-pc-windows-gnu 0.4.0. Root MIT license unchanged; inventory success is not notice completeness or human distribution clearance. Exact commands/outputs: `metadata-checks.json`, `metadata.stdout`, `notices-current.stdout`.

Read-only `python3 scripts/maintainer_readiness.py --repository CharlieJamesGwapo/anvilyn --root <this-checkout>` exited1/public_release_ready=false. Current blockers: disabled GitHub private vulnerability reporting; no observed default-branch protection/effective branch rules/required checks; the two notice-text gaps. Human responders/conduct contact, required checks/review/bypass/admin policy, license/distribution approval, independent assurance, intended-client acceptance and signing/provenance identity remain unreviewed. No identity/contact/legal approval was invented. Actual secret scanning/push protection remain observed enabled; funding inactive. All settings unchanged. Evidence: `maintainer-readiness.stdout`, `security-checks.json`.

## CI references and exact platform labels

Read-only gh lookup exited0 and confirmed the base runs:

- [Native downloaded-artifact verification 47008513823](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008513823): completed/success; 9450d4feb68bae99f17836f4b5fdf40ac89729ec.
- [Security 47008482945](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482945): completed/success; 9450d4feb68bae99f17836f4b5fdf40ac89729ec.
- [CI 47008482968](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482968): completed/success; 9450d4feb68bae99f17836f4b5fdf40ac89729ec.

**CI VERIFIED** applies only to that historical9450d4f source. **NOT VERIFIED** applies to hosted execution of the current dirty Doctor/simulation source. No workflows were dispatched or source uploaded. The existing immutable-action/least-privilege separate CI/security/native/MSRV architecture remains unchanged and Actionlint passed. Runner inventory and actual command exits are in `native-environments.json`. No current-source GitHub runner/image details exist to report.

## Files and working-tree state

Modified during this P1.2 task, compared with the captured dirty starting files:

- `ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md`
- `CHANGELOG.md`
- `IMPLEMENTATION_PLAN.md`
- `README.md`
- `TASKS.md`
- `crates/anvilyn-cli/src/main.rs`
- `crates/anvilyn-policy/src/lib.rs`
- `docs/ARCHITECTURE.md`
- `docs/CLI_REFERENCE.md`
- `docs/CONFIGURATION.md`
- `docs/DEVELOPMENT_LOG.md`
- `docs/INSTALLATION.md`
- `docs/SECURITY.md`
- `scripts/release.py`

Added during this task (nonignored source/docs/examples):

- `crates/anvilyn-cli/src/simulation.rs`
- `crates/anvilyn-cli/tests/simulation.rs`
- `crates/anvilyn-policy/src/simulation.rs`
- `crates/anvilyn-policy/tests/simulation.rs`
- `docs/POLICY_SIMULATION.md`
- `docs/TROUBLESHOOTING.md`
- `docs/superpowers/plans/2026-12-03-p1-2-simulation.ledger.md`
- `docs/superpowers/plans/2026-12-03-p1-2-simulation.md`
- `examples/policy-simulation/README.md`
- `examples/policy-simulation/anvilyn.toml`
- `examples/policy-simulation/workflow.json`

Preserved Doctor/report/manifest files verified byte-for-byte as noted above; other preexisting uncommitted files remain present. Requested local delivered report is `ANVILYN_P1_2_NATIVE_VALIDATION_POLICY_SIMULATION_REPORT.md`, ignored by Git. All evidence is retained locally under work/p1-2-validation; it is not uploaded evidence.

Starting exact Git status:

```text
 M ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md
 M CHANGELOG.md
 M IMPLEMENTATION_PLAN.md
 M README.md
 M TASKS.md
 M crates/anvilyn-cli/src/main.rs
 M docs/ARCHITECTURE.md
 M docs/CLI_REFERENCE.md
 M docs/DEVELOPMENT_LOG.md
 M docs/INSTALLATION.md
 M docs/SECURITY.md
 M scripts/release.py
?? ANVILYN_PLATFORM_ENGINEERING_REPORT.md
?? crates/anvilyn-cli/src/doctor.rs
?? crates/anvilyn-cli/tests/doctor.rs
?? docs/DOCTOR.md
?? docs/superpowers/plans/2026-12-03-structured-doctor.ledger.md
?? docs/superpowers/plans/2026-12-03-structured-doctor.md
?? examples/doctor/README.md
?? examples/doctor/anvilyn.toml
```

Final exact Git status:

```text
 M ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md
 M CHANGELOG.md
 M IMPLEMENTATION_PLAN.md
 M README.md
 M TASKS.md
 M crates/anvilyn-cli/src/main.rs
 M crates/anvilyn-policy/src/lib.rs
 M docs/ARCHITECTURE.md
 M docs/CLI_REFERENCE.md
 M docs/CONFIGURATION.md
 M docs/DEVELOPMENT_LOG.md
 M docs/INSTALLATION.md
 M docs/SECURITY.md
 M scripts/release.py
?? ANVILYN_PLATFORM_ENGINEERING_REPORT.md
?? crates/anvilyn-cli/src/doctor.rs
?? crates/anvilyn-cli/src/simulation.rs
?? crates/anvilyn-cli/tests/doctor.rs
?? crates/anvilyn-cli/tests/simulation.rs
?? crates/anvilyn-policy/src/simulation.rs
?? crates/anvilyn-policy/tests/simulation.rs
?? docs/DOCTOR.md
?? docs/POLICY_SIMULATION.md
?? docs/TROUBLESHOOTING.md
?? docs/superpowers/plans/2026-12-03-p1-2-simulation.ledger.md
?? docs/superpowers/plans/2026-12-03-p1-2-simulation.md
?? docs/superpowers/plans/2026-12-03-structured-doctor.ledger.md
?? docs/superpowers/plans/2026-12-03-structured-doctor.md
?? examples/doctor/README.md
?? examples/doctor/anvilyn.toml
?? examples/policy-simulation/README.md
?? examples/policy-simulation/anvilyn.toml
?? examples/policy-simulation/workflow.json
```

## Decisions, limitations and next milestone

- Bounded capability requests reuse the actual engine; full workflow/resource simulation and approval transitions are deferred. Cost if this distinction is ignored: a simulated allow could be mistaken for execution permission. Reports/docs explicitly prohibit that interpretation.
- Confined files retain file_read/limits; stdin permits diagnosing disabled reads. Real config is required instead of implicit defaults. Cost: callers must supply config/input intentionally; this avoids silently evaluating unintended broad defaults.
- Reviewer set native Linux/Windows aside for lack of execution evidence. Disposition: BLOCKED/NOT VERIFIED, compilation only. Cost of assuming parity would be an unsupported cross-platform security claim. No deferred Minor findings.

This feature does not add an executable workflow graph, agent identity/permission inheritance, policy-diff engine, replay, gateway, budget scheduler, provider integration, approval store or OS sandbox. Actual resource/integration/audit success remains unverified by simulation. No new performance/memory/concurrency measurement was made; do not reuse previous Doctor timings as evidence for simulation.

Recommended next milestone: obtain an explicitly authorized native route for this exact source, then execute Linux/Windows Rust/tooling/Doctor/simulation/Windows ACL and downloaded-binary/MCP acceptance, recording real runners/commands/exits/counts and fixing actual failures. In parallel only under appropriate owner decisions, close reporting/branch/notice/human release gates. After native acceptance, consider a separately scoped policy security diff; do not add real workflow execution or approval claims without their missing architecture. No request to push or change settings is implied by this report.

Final verification: all recorded file hashes remained unchanged after validation/reporting;69 local Markdown links resolved with no missing targets; git diff --check exited0, index empty and HEAD unchanged. Evidence: work/p1-2-validation/final-verification.json. Later tracked edits were documentation only; no subsequent source change is hidden behind old test results.
