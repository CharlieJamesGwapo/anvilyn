# ANVILYN P1.5 client and maintainer acceptance

Date:2026-12-03 (Asia/Manila).

## Status

Current-source named-client and native acceptance: PENDING actual execution. Public-release readiness remains FAIL / human decisions pending. Source commits/pushes and verification are authorized; publishing/signing/tags/deployment/security-setting changes are prohibited.

Started clean main e2fad7afab26227eb8495803912080fd1ad72a70. Rust/runtime/policy/audit/Windows ACL implementations, Cargo.lock and root MIT remain unchanged. No prior work was reset/stashed/cleaned/discarded. Existing P1.4 evidence is historical, not current-source acceptance.

## Implemented and preliminary evidence

Add source-only client_protocol observer/STDIO relay with strict allowlisted metadata, exclusive no-link logs,1MiB line/2MiB log/128 pending/2048 record limits, duplicate/nonstandard/malformed JSON rejection, exact ten read-only tool inventory observations, response correlation and incomplete-session failure. No arbitrary argument/content/error/ID/unknown values are retained. Real server child cleanup and signal-handler restoration are tested. The relay is verification infrastructure, not the default production client launch command, a runtime capability or an OS sandbox; Windows evidence logs do not claim the audit store protected DACL policy.

Eleven focused tests passed after genuine RED runs for missing observer, session/nonstandard JSON behavior, initial log-failure cleanup and signal restoration. The first implementation test import setup needed the scripts search path; that intermediate failure is retained. Full current checks remain pending. Raw outputs/exits are retained under work/p1-5.

Prepared six independent fresh client sessions. Actual installed versions/help: Codex CLI0.144.6, Claude Code2.1.293, OpenCode1.18.27, all exit0 under isolated configuration and macOS sandbox. Generated the installed Codex app-server JSON schema, exit0. Cursor and Gemini CLI executables/apps are unavailable in the inspected environment: BLOCKED, not tested. No model turn, login, provider request or personal configuration change was made.

The macOS sandbox denied a connection to a verified reachable loopback listener and protected synthetic file read/write attempts, all errno1. Child environment is an explicit allowlist without provider credentials; actual HOME remains unchanged, each client's own configuration variables point to task fixtures. Profile denies personal home read contents except trusted task/client trees and ancestor traversal, and personal home writes except task workspace. Actual network denial is OS-enforced. Profile/evidence hashes and scoped named-client results will be recorded after real sessions.

## Maintainer readiness and limits

MAINTAINER_HANDOFF.md provides read-only onboarding, an offline fictional response/conduct tabletop and a concrete source/target/client/legal/publisher decision packet. CLIENT_TESTING.md defines availability/connection/discovery/invocation/denial/audit/termination/repeated-session evidence. Both guides are candidate payloads. No human identity/contact/SLA/legal approval or signer was invented. An offline tabletop is not a real notification test. The automated readiness checker remains GET-only and public_release_ready=false.

Existing administrative/human gates remain pending: private reporting, branch governance, accountable security/conduct recipients, legal/distribution treatment, publisher identity/custody, independent assurance and intended-client approval. Funding remains optional/inactive. Recheck actual remote observations before final report; do not change settings.

Native server/proxy tests do not establish installed-client execution on Linux/Windows. Codex backend direct no-model calls, Claude health/discovery and OpenCode V1 health/discovery are separate scopes. Model-selected conversations, approval UI, in-session reconnect, Cursor/Gemini and installed clients on other OSes remain untested unless actually executed. No universal MCP compatibility claim is made.

## Required remaining validation

Run full Cargo formatting/check/all-target/strict Clippy/workspace tests/release, Rust1.89, tooling, Actionlint, current strict advisory/notice checks, read-only readiness, real installed-client sessions and exact-source hosted CI/Security/native Ubuntu/Windows downloaded-binary acceptance. Preserve commands/exits/counts/skips/runner/source/artifact/client metadata, including failures. Update TASKS/CHANGELOG and this report only with observed results.

Recommended P1.6: owner-led maintainer decisions and separately authorized broader intended-client/platform acceptance before new execution authority. No prohibited operation is authorized by a passing test or by this report.

## Reviewed local validation — PASS

Full shared native profile on macOS ARM64/Rust1.100.1: cargo fmt --all -- --check; cargo check --workspace --locked; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --locked (124 passed,0 ignored, doctests0); cargo build --release --locked -p anvilyn-cli; Python tooling102 tests,0 skipped. Every command exit0. Rust1.89 all-target checks/124 tests, compile-only Linux GNU/Windows GNU/MSVC checks, Windows MSVC strict Clippy and Actionlint also exit0. Actual argv/exits/logs: work/p1-5/validation/reviewed-local and reviewed-checks.

Fresh strict cargo-audit0.23.0 against cloned advisory DB95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b: exit0,0 advisories/warnings/ignores. Locked notice inventory158 registry packages/96 blocks/0 gaps, completeness/integritytrue, legal approvalfalse. Read-only readiness exit1 for private_reporting and branch_controls only; all seven manual reviews remain unreviewed, public_release_ready=false. No controls or settings changed.

Independent review found no P1/P2 defect, and one P3 stdin-stream leak on initial log failure. A real-Popen stream-closure assertion failed first, then passed after explicit cleanup;11 focused tests passed with ResourceWarning treated as error. Original RED/GREEN and intermediate failures are retained. No security assertion, timeout, ignore or test was weakened. Named-client and current-source hosted acceptance remain pending actual execution after source commit.

## Initial actual client attempts and instrumentation correction

At clean2fe6843335a725af18d6a0fc1d1dd826ccc7e0e8, all three installed clients initialized/discovered the exact ten read-only tools in independent synthetic sessions. OpenCode sessions1/2 passed with actual child exit0 evidence. Codex sessions1/2 and diagnostic3/4 failed resource read with app-server error-32603 (MCP initialize connection closed); those failures are retained. Waiting for resource inventory did not resolve the error, so the cache-readiness hypothesis was rejected. The actual cause was shared single-file exclusive observer logging: Codex starts another MCP transport for the resource API, and a second observer correctly refused to overwrite the existing evidence file.

The observer now supports --log-directory: every transport creates a new exclusive UUID-named file, still rejecting links and existing-file collisions. The single-file mode remains exclusive. No append/overwrite bypass was added. Two additional real-server/history regressions failed before implementation, then13 focused tests passed with resource warnings as errors. Corrected-source actual Codex and native execution remain required.

Claude sessions1/2 exited0 after successful actual discovery, but did not leave an observer closing record. The protocol transcripts are not accepted as proof of observer/server exit0. Independent synthetic audit files contain runtime_start/success and runtime_stop/success, and a targeted process inventory found no matching new client observer/server processes. Thus runtime audit shutdown is observed, while exact observer exit/termination mechanism is UNVERIFIED; no forced termination is relabeled clean EOF. Tool invocation through Claude remains UNTESTED. No security setting or personal configuration was changed.

Corrected observer rehearsal session5 completed all seven Codex cases across three actual transports, with client EOF/exit0, every transport exit0 and no synthetic secret in protocol/audit. This rehearsal used modified source and is not substituted for clean-source acceptance. Full corrected local checks passed124 Rust/104 tooling,0 ignored/skipped; Rust1.89/alternate compilation/strict Clippy/release/Actionlint and current strict advisory/notice checks also passed. Fresh clean-source client/native execution remains pending. Initial and regression evidence is versioned under docs/validation/2026-12-03/p1-5/initial-2fe6843/.
