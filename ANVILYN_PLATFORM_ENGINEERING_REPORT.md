# ANVILYN platform engineering report

Date:2026-12-03 (Asia/Manila). Repository: https://github.com/CharlieJamesGwapo/anvilyn.

## Executive summary and source identity

The selected coherent P1 milestone is structured Doctor diagnostics. It adds actual PASS/WARN/FAIL findings, fixed-text remediation and safe failed-command reports while retaining existing configuration, policy, runtime and audit enforcement. Existing Policy Explain/Security Inspector were reused. No workflow, identity, provider, graph or replay engine was invented.

Local implementation and available validation are complete; cross-platform acceptance and public-release readiness are incomplete. Current owner restrictions prohibit pushing, publishing, signing, tags, deploying, distributing artifacts and repository/security settings changes. Work remains uncommitted and unpushed on `main`; index is empty. No commits, uploads, release dispatches or settings mutations were performed for this increment.

- Local HEAD and remote `refs/heads/main`, verified with read-only `git ls-remote --exit-code origin refs/heads/main`: `9450d4feb68bae99f17836f4b5fdf40ac89729ec`; exit0. Origin remains `https://github.com/CharlieJamesGwapo/anvilyn.git`.
- Working tree is dirty with the modifications/new files listed below. There is no new tested commit SHA. Historical HEAD alone does not identify these changes.
- Per-file source snapshot: `work/doctor-validation/source-snapshot.json`, recorded aggregate `0eafecc171c04aa7155c24bd93b80995e10cb276102e37fdacebd7996bdc9e5d`. It covers sorted source/manifests/scripts/workflows, excluding documentation, examples, ignored work and outputs. Every recorded file hash was rechecked after validation and remained unchanged. Example configuration and docs are separately listed below.
- Tested optimized local executable SHA256: `987253c6c32d8ce0e05d7d6f6ec807eba107d41ae67b90dd119bdef6ac059a9d`; rechecked after benchmark/validation. Hashes identify bytes; they do not establish authenticity or signing.
- Actual local platform: `macOS-15.5-arm64-arm-64bit`; pinned Rust toolchain1.100.1, MSRV1.89.0, Python3.9.6. Cargo version commands exited0 for both toolchains. Current tests use this Mac, not a hosted runner.

## Existing architecture reviewed

The workspace has nine crates: core/config/lifecycle/trusted executable resolution; policy/capability and confined filesystem access; storage; audit; project context; data-only skills; MCP/runtime/server; owner CLI; isolated Windows security helper. Eight application crates retain unsafe-code prohibition; Windows SDK unsafe calls remain isolated in the existing helper. The fixed ten-tool MCP ceiling is read-only. There is no general workflow executor, provider runtime, per-agent identity hierarchy, executable skill/plugin loader, durable approval engine or OS sandbox.

Reviewed CLI dispatch, strict configuration and root/limit validation, Policy authorization/explanation APIs, runtime lifecycle/health, audit bounds/redaction, Unix modes and protected Windows DACL implementation, retained object handles, Git resolution, tests, examples, manifests/lockfile, packaging and CI/native/security/MSRV workflows. Existing native8C acceptance and next-generation plans were read before changes. No working storage/policy/MCP/Windows implementation was rewritten; no dependencies, manifest, lockfile or license were changed.

## Feature status

| Feature | Status | Evidence and scope |
| --- | --- | --- |
| Structured Doctor local runtime diagnosis | IMPLEMENTED AND TESTED | New private CLI module;11 real process tests plus2 unit tests passed on this Mac; full104-test workspace suite passed. |
| Doctor Linux/Windows support | IMPLEMENTED, PARTIALLY VERIFIED | Linux GNU and Windows GNU/MSVC all-target checks passed; MSVC strict Clippy and Windows MSRV check passed. No new native execution. |
| Policy Explain / Security Inspector | IMPLEMENTED AND TESTED | Existing shared evaluator and owner CLI retained; existing decision/process/confinement suites reran successfully. No new runtime authority. |
| Offline local onboarding example | IMPLEMENTED AND TESTED | Real example configuration copied into an isolated test project; DoctorPASS, tools2, Gitnot_required, inspection succeeded and config unchanged. No provider account needed. |
| Nonexecuting policy simulation | DEFERRED | Needs a bounded declarative request format and explicit simulated-versus-executed contract; no misleading command placeholder. |
| Agent permission graph | DEFERRED | Current fixed policy has no agent identities or inheritance hierarchy. Identity/grant model is prerequisite. |
| Security diff | DEFERRED | Needs a reviewed normalized comparison format and escalation semantics. Current Security Inspector is single-configuration inspection. |
| Workflow replay | DEFERRED | No workflow engine exists; metadata audit is not a deterministic replay log. Sanitization, external effects and nondeterminism need a design. |
| General MCP security gateway | DEFERRED | Existing input/output/permission/timeout/audit limits remain implemented; third-party server mediation and trust propagation are not implemented. |
| Configurable execution/provider budgets | DEFERRED | Existing bounded inputs/outputs/traversal/audit/timeouts remain; there is no provider/workflow scheduler to enforce new usage budgets. |
| Expanded SDK/identity/workflow/provider ecosystem | DOCUMENTED ONLY | P0–P4 roadmap and prerequisites, no fake implementation or external API stability guarantee. |
| Changed-source native Linux/Windows acceptance | BLOCKED | No local native route found; uploading current source conflicts with the latest no-push/no-distribution restrictions. |
| Maintainer/public-release readiness | BLOCKED | Actual readiness command exits1; administrative, notice and human decisions remain open below. |

## Implementation and security behavior

`crates/anvilyn-cli/src/doctor.rs` composes existing APIs. `Diagnosis` contains a structured report and the original typed optional error. Report schema1 preserves the successful health/configuration/policy/audit/tool-count/Git fields, adding scope, platform, findings, summary, lifecycle and explicitly not-assessed integrations. Each finding has a fixed id/status/severity/description/why/remediation/user_action_required. Underlying paths, config contents, environment values and raw errors are never interpolated.

Doctor dispatch now occurs before the normal configuration early-return so invalid config receives a structured FAIL on stdout. Exit1 and the existing safe stderr code/message remain; successful/WARN diagnoses exit0. Default output remains pretty JSON; --json is compact. MCP STDIO dispatch/output is unchanged. Malformed configuration or a failed Policy constructor stops before audit creation. Runtime still performs mandatory policy revalidation, so an earlier diagnostic decision cannot grant access.

Effective tool count comes from actual authorization. An empty allowlist warns without adding grants. Disabled/ungranted Git is not searched. Otherwise the existing trusted external-candidate resolver is used without executing Git or exposing its path; presence does not establish version or repository compatibility. Missing optional Git warns. Doctor never changes config or installs integrations.

Actual runtime initialization and shutdown remain required, including private audit creation/start/stop metadata. Insecure/corrupt/full stores are refused without repair, permission changes or deletion. A capacity test makes startup fit while shutdown does not; the result is FAIL/ready=false, with prior history and the newly persisted startup event preserved. Successful healthready remains an initialization snapshot for JSON compatibility; lifecycle=stopped clarifies no daemon remains.

No new dependency, unsafe block, MCP tool, permission grant, external program execution or explicit network request was added. Filesystem operations on owner-selected network roots/mounts/PATH entries can cause OS network traffic; offline use requires local storage/trusted local entries. This is not an OS sandbox or a boundary against same-user/admin processes. Windows ACL code is unchanged; this report does not certify its behavior from Mac results.

## Regression coverage and failure history

Initial four process tests actually failed (exit101) against the old output path for missing structured fields/failure reports, then passed (exit0) after implementation. Original outputs: `work/doctor-validation/initial-red.log`, `initial-green.log`. Additional regressions were added without claiming separate red phases for every existing enforced boundary.

New process cases cover successful init/report compatibility and unchanged config; malformed private-token config with no audit/echo; empty allowlist; invalid glob; corrupt audit preservation; startup-success/shutdown-capacity-failure; Unix insecure0644 store rejection without repair; Unix external fake-Git candidate not executed; Windows missing-Git WARN; Unix symbolic config rejection; expanded write/shell/network/Git/approval/root/depth/size settings refused; and the real two-tool walkthrough. The Windows-only missing-Git case compiled but did not execute here; Unix resolver intentionally considers `/usr/bin`. Two unit cases cover error-forcedFAIL without raw-detail echo and optionalWARN aggregation/severity. Eleven process cases and two unit cases executed on this Mac. Existing104 total includes91 prior Unix tests.

Fresh internal read-only source review reported no Critical/Important defect; reviewer ran no extra tests or native jobs. This is an internal engineering review, not an external security audit or legal approval.

## Local Rust, tooling and workflow checks

All listed commands actually ran. `work/cargo` selects project-local Rust/Cargo homes. Exact argv, durations, exits and command output are retained in `work/doctor-validation/final-local/checks.json` plus sibling logs and `final-checks/checks.json` plus sibling logs. The outer runner and shared native-profile runner both exited0. All-target checks compile examples/tests; they do not execute foreign-platform binaries.

| Command | Actual result |
| --- | --- |
| `work/cargo fmt --all -- --check` | exit0 |
| `work/cargo check --workspace --locked` | exit0 |
| `work/cargo check --workspace --all-targets --all-features --locked` | exit0 |
| `work/cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit0 |
| `work/cargo test --workspace --locked` | exit0;104 passed,0 ignored; doctests0 cases |
| `work/cargo build --release --locked -p anvilyn-cli` | exit0 |
| `/Library/Developer/CommandLineTools/usr/bin/python3 -m unittest discover -s scripts/tests -v` | exit0;77 passed,0 skipped |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked` | exit0 |
| `work/cargo +1.89.0 test --workspace --locked` | exit0;104 passed,0 ignored |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-unknown-linux-gnu` | exit0 |
| `work/cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` | exit0 |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-gnu` | exit0 |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc` | exit0 |
| `work/release-tools/actionlint -color` | exit0 |

The pinned workspace test run passed104/104, zero ignored; MSRV workspace run independently passed104, zero ignored. Doctest invocations passed with zero cases. Tooling passed77/77, zero skips on macOS. These are separate suites; test counts are not inflated by summing MSRV reruns. Windows helper/native ACL tests were not executed in this current-source run.

The real optimized-binary tooling test `test_native_cli_candidate_extraction_and_smoke` passed. It exercises local archive/checksum/hash validation, extraction, version/Doctor startup, MCP STDIO initialization/discovery/invocation, denied traversal, synthetic-secret redaction and EOF shutdown. Packaging roundtrips include the new Doctor documentation/example payload. This was local Mac execution of temporary test fixtures, not a new hosted download or public artifact distribution.

## Dependency, license and governance checks

Actual strict command: `work/native-validation/security-tools/bin/cargo-audit audit --db work/doctor-validation/advisory-db --file Cargo.lock --no-fetch --json --deny warnings`; exit0. Tool `cargo-audit 0.23.0`; fetched database commit `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`. `audit.json` records167 lockfile packages,1596 database advisories, vulnerabilitycount0, warnings{}, ignorelist[]. No warning/advisory suppression was added. This is a point-in-time known-advisory check, not proof of dependency safety.

`work/cargo metadata --format-version 1 --locked --offline` and `python3 scripts/check_notices.py --metadata work/doctor-validation/metadata.json` exited0. Inventory matches158 registry dependencies (nine workspace packages); legal_approval=false. Collected notice text remains absent for `winapi-i686-pc-windows-gnu 0.4.0` and `winapi-x86_64-pc-windows-gnu 0.4.0`. Inventory coverage is not complete notice/legal clearance. Existing MIT licensing and contribution/conduct/security/maintainer instructions remain unchanged; no legal approval was invented.

Read-only maintainer readiness returned exit1 / public_release_ready=false. `maintainer-readiness.json` records disabled GitHub private vulnerability reporting, no observed default-branch protection/effective rule types, and the two notice-text gaps. Secret scanning and push protection were observed enabled. Funding configuration is inactive. Actual private responders, conduct recipient, required-check/review/bypass/admin policy, notice/license treatment, independent security assurance, intended-client acceptance, publisher/signing identity and provenance custody require human decisions. No identities/contacts or approvals were invented.

Additional read-only dependency automation review: no Dependabot configuration file; automated-security-fixes GET exited0 with enabled=false/paused=false. Vulnerability-alerts GET exited1 with no data; availability/permissions are unresolved and must not be reported as definitively disabled. No repository/security setting was changed. Snapshot evidence: `governance-and-environments.json`.

## CI status and platform coverage

Fresh read-only GitHub lookup confirmed these existing runs at the unchanged base:

- [Native downloaded-artifact verification run47008513823](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008513823): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.
- [Security run47008482945](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482945): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.
- [CI run47008482968](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482968): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.

These are historical base acceptance and do not test this dirty source tree. The prior acceptance report records91 Unix/87 Windows Rust and77 tooling tests with five explicit Windows POSIX skips, including native Windows helper13/storage3; those are not new Doctor results.

Current native execution: macOS15.5 arm64,104 Rust/77 tooling, passed. Current LinuxGNU and WindowsGNU/MSVC: compilation/lint only, passed. Local docker/podman/qemu-system-x86_64/pwsh were not found on PATH; this is an environment observation, not proof no VM exists anywhere. No authorized local native environment was identified. Current-source hosted native Linux/Windows checks remain BLOCKED because source upload is prohibited. No workflow was dispatched on old source and misrepresented as validating new code. Existing separate CI/security/native/MSRV workflow architecture was preserved and linted; no workflow permission changes or hidden continue-on-error were introduced.

## MCP compatibility

Current protocol/executable regressions passed on this Mac: initialization, discovery, bounded project invocation, permission denial/confinement, audit/redaction, clean EOF and protocol-only STDIO. Doctor findings do not assert a connected MCP client.

No named client was newly tested for this increment. Historical `docs/CLIENT_VALIDATION.md` scopes CodexCLI0.144.6, ClaudeCode2.1.293 and OpenCode1.18.27 discovery, with deeper Codex app-server resource/invocation/denial coverage. It does not establish new interactive/model-flow acceptance for this binary. Cursor and GeminiCLI remain untested; universal MCP compatibility is not claimed.

## Measured local process latency

Existing bounded benchmark ran20 measured warm samples per case after two warmups, synthetic32-source-file project, no external services; exit0. Binary hash is recorded above. Raw samples and limits: `work/doctor-validation/benchmark.json`.

| Case | Median ms | p95 ms |
| --- | --- | --- |
| version_startup | 5.530 | 5.940 |
| security_inspector | 5.523 | 5.763 |
| runtime_doctor | 23.960 | 24.571 |
| project_inspection | 44.745 | 49.427 |

These include process spawn; runtime cases include mandatory audit writes. Doctor also performs a diagnostic Policy construction before mandatory Runtime validation. OS scheduling/caches were uncontrolled; no controlled before/after regression claim, cross-platform comparison or cold-start guarantee is justified. Memory high-water, isolated policy latency, audit throughput, workflows/concurrency and provider costs remain unmeasured.

## Files changed

Modified existing tracked files and new source/docs/examples are listed together; `git status --porcelain --untracked-files=all` distinguishes their state. No file was staged. The local delivered report copy under outputs is ignored and not a software/source bundle.

- `ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md`
- `ANVILYN_PLATFORM_ENGINEERING_REPORT.md`
- `CHANGELOG.md`
- `IMPLEMENTATION_PLAN.md`
- `README.md`
- `TASKS.md`
- `crates/anvilyn-cli/src/doctor.rs`
- `crates/anvilyn-cli/src/main.rs`
- `crates/anvilyn-cli/tests/doctor.rs`
- `docs/ARCHITECTURE.md`
- `docs/CLI_REFERENCE.md`
- `docs/DEVELOPMENT_LOG.md`
- `docs/DOCTOR.md`
- `docs/INSTALLATION.md`
- `docs/SECURITY.md`
- `docs/superpowers/plans/2026-12-03-structured-doctor.ledger.md`
- `docs/superpowers/plans/2026-12-03-structured-doctor.md`
- `examples/doctor/README.md`
- `examples/doctor/anvilyn.toml`
- `scripts/release.py`

Plan/ledger preceded product code. Tutorial/config are automatically exercised by the new process suite. Release payload inventory adds exactly the Doctor guide and two example files; no packaging security code was rewritten. Local evidence is ignored scratch data under work/doctor-validation, not committed hosted acceptance. Original failures are retained.

Example configuration SHA256: `b4b2d2ffe33d3da49581591c13745e560f41140c60926b0a894f3ed9ea7ccf83`. Doctor guide SHA256 at report generation: `5c70e1c6c82352b0fe9c3b2067a9592f5d687e558c4cadab28b8c3b8ffee47b6`.

## Remaining blockers and recommended next milestone

1. Obtain an authorized route to native execution of this exact Doctor source; run existing Linux/Windows CI, Windows-only Doctor regression, Windows ACL suites and downloaded-binary/MCP acceptance. Record actual commit or exact source identity, runners, Rust versions, exits/counts and fix real failures. Current native acceptance remains incomplete.
2. Have the owner choose/configure private security reporting/responders, conduct recipient and main review/required-check policy; verify benign private reporting and effective branch rules. Settings changes need separate authorization.
3. Complete the two exact-source notice gaps and human license/distribution review, independent security assurance and intended-client acceptance. Select authenticity/provenance/signing policy before any separately authorized release; checksums alone are insufficient.
4. After native acceptance, design the next P1 bounded nonexecuting policy simulation increment using the existing pure evaluator. Do not imply workflow execution or introduce live effects. Graph/diff/replay/third-party gateway/provider budgets wait for their reviewed prerequisites.

Local Doctor functionality is implemented and tested; broader platform expansion, new native acceptance and public-release approval remain incomplete. Nothing was pushed, published, signed, tagged or deployed.

Final documentation/Git verification:52 local Markdown links resolved with zero missing targets; git diff --check exited0; index remained empty and HEAD unchanged. Recorded source hashes still matched the tested files. Evidence: work/doctor-validation/final-review.json. Final edits were documentation only; no Cargo rerun was represented as necessary or performed after those edits.
