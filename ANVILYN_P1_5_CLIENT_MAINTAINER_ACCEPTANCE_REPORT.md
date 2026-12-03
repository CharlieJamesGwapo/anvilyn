# ANVILYN P1.5 client and maintainer acceptance report

Date:2026-12-03 (Asia/Manila).

## Decision

**Native engineering acceptance: PASS at `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`. Intended-client acceptance: PARTIAL. Public-release readiness: FAIL / human decisions pending.** Available client scenarios were actually executed, but Cursor availability/Gemini trust policy, other named-client platforms, broader model/UI flows and some relay teardown evidence remain unavailable/unverified. No universal MCP compatibility or human approval is claimed.

All source changes were authorized for commits/pushes to main and native verification. No publication, artifact signing, tags, deployment or security-setting change was performed. CI artifacts are validation candidates/evidence only. This report/evidence follow-up changes no runtime/observer/test/workflow code; its final-main execution will be recorded independently in the delivered report and GitHub runs.

## Source identity and preservation

Started clean main e2fad7afab26227eb8495803912080fd1ad72a70. Initial implementation2fe6843335a725af18d6a0fc1d1dd826ccc7e0e8 had a verified observer limitation, corrected in `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`. No existing work was reset/cleaned/stashed/discarded. Rust/runtime/policy/audit/Windows ACL code, Cargo.lock, registry dependencies and root MIT license remain unchanged.

- Accepted corrected commit `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`, Git tree `49762953c7b6fc50c3c20d2f443df40af8aa545c`.
- Clean full source inventory aggregate `310177b03267a884e2838f18dfd0d86d49973bfabd06fb86cbb182063c531087`; code/examples digest `5fefa6d09835a6c06bc2ff2422e16ddefa5344824991d36711689ddc7377f687`.
- [Per-file source inventory](docs/validation/2026-12-03/p1-5/c0388d9/source-inventory.json): sorted path/type/Git-style mode/size/SHA256, aggregate SHA256 over canonical JSON records; ignored work/outputs excluded and links hashed as link text.
- Mac ARM64 executable SHA256 `d8694de0ef7fa113b0c0692bcf37c4bce15f830579530d3283bd1cf7144abe92`, rebuilt from the clean corrected source with cargo build --release --locked -p anvilyn-cli, exit0. The actual client sessions record this source revision with source_dirty=false. Binary SHA is integrity evidence, not publisher identity.

## Implemented

Added verification-only scripts/client_protocol.py with allowlisted metadata, request/response correlation and limits1MiB/line,2MiB/log,128 pending/128-character IDs and2048 records per transport. Unknown names/versions/error codes become other; arguments/content/resource URIs/messages/IDs/environment values never enter observation logs. Invalid/duplicate/nonstandard JSON, incomplete responses and observation failures cannot create successful evidence.

--log remains an exclusive single-transport file. --log-directory creates independent UUID-named exclusive files for clients with multiple transport pools, without appending/overwriting history or weakening no-link checks. POSIX evidence logs use0600; Windows evidence logs do not claim the audit store protected-DACL policy. Child handles/streams are closed/reaped, failed early output is handled, signal handlers restored, and idle session wall-clock bounds belong to the outer probe. This is not an OS sandbox or a new MCP/runtime capability.

Added13 tooling regressions and real-server forwarding/cleanup/multi-transport cases. Added MAINTAINER_HANDOFF.md and CLIENT_TESTING.md to candidate payloads; updated maintainer/setup/security/workflow/contributor docs. The handoff gives read-only onboarding, an offline fictional security/conduct tabletop and a concrete source/target/client/license/publisher review packet. No real security report/message, contact, role acceptance, SLA or legal decision was invented. All seven human reviews remain unreviewed.

## Actual installed-client matrix — macOS ARM64 only

| Client / measured version | Exact read-only discovery | Actual invocation/denial/redaction/audit | Shutdown evidence | Acceptance scope |
| --- | --- | --- | --- | --- |
| Codex CLI0.144.6 app-server | PASS in two clean sessions, ten expected read-only tools | PASS in both: context resource, project inspection, traversal/sensitive-file denials, secret-line redaction, metadata-only success/denial audit | Client stdin EOF/exit0 both; runtime start/stop3/3 both. Relay exit0 records3/3 in session6,2/3 in session7; third record absent | Backend cases PASS; full relay teardown PARTIAL/UNVERIFIED |
| Claude Code2.1.293 --bare mcp list | PASS in two clean sessions | UNTESTED through this client; no model/provider request used | Health exit0 and runtime audit start/stop both; no relay closing record in either session | Discovery/runtime-audit scope PASS; relay termination UNVERIFIED; overall PARTIAL |
| OpenCode1.18.27 V1 --pure mcp list | PASS in two clean sessions | UNTESTED through this client | Health exit0, runtime audit start/stop and relay child exit0 both | Discovery/shutdown scope PASS; invocation not claimed |
| Cursor | BLOCKED: no executable in PATH or app match in inspected standard application folders | Not executed | Not executed | Configuration example only |
| Gemini CLI0.72.0 workspace-only | BLOCKED by default untrusted-folder policy in two actual health commands (exit0, no MCP initialization) | Not executed | No server launched | Version/help verified; connection/invocation not accepted |

All three present clients requested actual initialize/server-discover and tools/list, corroborated at the real binary by exact tool names/read-only hints. Native server/proxy tests are separate from named-client execution. Codex uses local app-server backend APIs and an isolated ephemeral thread; no turn/start or model selection. Claude/OpenCode health results are not invocation/approval-UI evidence. Independent fresh sessions do not test automatic in-session reconnection. Desktop/TUI conversations, named clients on Linux/Windows and OpenCodeV2 remain untested.

[Actual client summaries, original metadata and audit records](docs/validation/2026-12-03/p1-5/c0388d9/clients/client-acceptance-summary.json). Original full-session FAIL/incomplete records remain retained even where individual functional cases passed. A targeted process inventory found no remaining new observer/server processes; this does not substitute for an unobserved exit code or mechanism. Client digests identify the installed entrypoint, not every transitive client module or a client supply-chain audit.

## Isolation and client evidence

Clients used fresh synthetic roots and their documented configuration directories under task fixtures, an explicit child environment without provider credentials and unchanged real HOME. No login/authentication, personal configuration mutation or provider/model request was performed. OS sandbox denied network, personal home content reads except task/installed-client trees and ancestor traversal, and personal home writes except the task workspace. The profile is a test boundary, not a product sandbox.

Actual profile SHA256 `b469346750a485cf5547029628d1552bed6754bc7ba541b65a1f711d13217fe6`. A reachable loopback listener was verified first; sandbox connection and protected synthetic file read/write were denied with errno1. [Calibration/profile/source helpers](docs/validation/2026-12-03/p1-5/c0388d9/clients/README.md) preserve the actual scope/exceptions. All fixtures/logs were retained. The observer is source-only instrumentation; normal binary installation/client examples launch ANVILYN directly and require no Python relay.

Installed Codex JSON schemas were generated by its actual binary under isolation, exit0, and checked for request shapes. The real client commands/versions/exits/entrypoint hashes and per-transport metadata are retained; raw project/API response contents are not publication evidence. Primary usage references: [Claude MCP](https://code.claude.com/docs/en/mcp), [Claude CLI](https://code.claude.com/docs/en/cli-reference), [OpenCode V1](https://opencode.ai/v1/docs/mcp-servers/). Actual installed-version observations take precedence over assumptions from newer documentation.

## Failures and resolutions

Initial Codex sessions1/2 and diagnostic3/4 at2fe6843 failed resource reads with app-server error-32603, reporting an initialize-connection closure. Waiting for the resource inventory did not fix it; that hypothesis was rejected. Codex started another MCP transport, while the original single-file observer correctly refused an existing log. Per-transport exclusive directories fixed the instrumentation conflict. Two new history/real-server tests failed before implementation and passed after. A dirty rehearsal session5 is excluded from clean-source acceptance; corrected clean sessions6/7 independently exercised all seven backend cases.

Session7 retained its incomplete full-session result because one relay closing record was absent despite all runtime audit stops. Claude likewise lacked closing records. These are unresolved observation limits, not converted into exit0 or clean EOF. OpenCode passed its narrower scope. Cursor absence, Gemini trust policy, other platforms/flows remain explicitly blocked/untested. Initial attempts and their raw safe metadata are preserved in [initial evidence](docs/validation/2026-12-03/p1-5/initial-2fe6843/README.md).

Development RED/GREEN also covered malformed/correlation/session bounds, early log-output failure cleanup, signal restoration and stdin stream closure. Independent review found no P1/P2 issue and one P3 unclosed-stdin defect; a real-Popen assertion reproduced it, explicit closure fixed it and13 focused tests passed with ResourceWarning as error. A local collector missing-import error was corrected using the saved actual command output, not by inventing a client result. No security assertion, timeout, test or advisory finding was relaxed/removed.

## Local validation

macOS ARM64 Rust1.100.1: cargo fmt --all -- --check; cargo check --workspace --locked; all-target/all-feature locked check; strict locked all-target/all-feature Clippy -D warnings; workspace tests124 passed/0 ignored/doctests0; optimized CLI build;104 tooling tests/0 skipped. Every exit0. Rust1.89 all-target checks/124 tests, Actionlint, compile-only Linux GNU/Windows GNU/MSVC checks and Windows MSVC strict Clippy also exit0. These foreign-target checks are compilation, not execution.

Actual local argv/exits/counts: [local checks](docs/validation/2026-12-03/p1-5/c0388d9/local-checks.json), [MSRV/target/Actionlint checks](docs/validation/2026-12-03/p1-5/c0388d9/local-additional-checks.json), [strict security commands](docs/validation/2026-12-03/p1-5/c0388d9/local-security-checks.json). Fresh strict audit0.23.0 used DB95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b with no advisories/warnings/ignores; notice inventory158registry/96blocks/0gaps, legal approvalfalse. No production Cargo registry dependency or unsafe Rust code was introduced. The separate workspace-only Gemini validation-tool bootstrap is documented below.

## Exact-source hosted workflows

- [CI 47050670433](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47050670433): completed/success at `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`.
- [Security 47050670709](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47050670709): completed/success at `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`.
- [Native downloaded-artifact verification 47050706003](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47050706003): completed/success at `c0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0`.

| Native host | Actual image/version/architecture | Rust passed/ignored | Tooling run/passed/skipped | Result |
| --- | --- | --- | --- | --- |
| windows | win25-vs2026 / 20261123.321.1 / X64 | 115 / 0 | 104 / 99 / 5 | PASS |
| linux | ubuntu26 / 20261122.9.1 / X64 | 123 / 0 | 104 / 104 / 0 | PASS |

Actual native compiler 1.100.1 (20ddd0171 2026-11-25). Counts are per invocation, not sums across repeats. Windows five POSIX-only tooling skips remain explicit; all13 new observer cases executed. Windows helper13 preflight/storage ACL3 passed and are included/repeated in the115 workspace cases, not additional unique tests. Unsupported administrator/multi-account scenarios are not inferred passed.

- Native checks (windows-latest): 115 Rust /0 ignored, 104 tooling /5 skipped; actual image {'image': 'windows-2025-vs2026', 'version': '20261123.321.1'}; every command exit0.
- Rust 1.89 minimum (windows-latest): 115 Rust /0 ignored; actual image {'image': 'windows-2025-vs2026', 'version': '20261123.321.1'}; every command exit0.
- Native checks (ubuntu-latest): 123 Rust /0 ignored, 104 tooling /0 skipped; actual image {'image': 'ubuntu-26', 'version': '20261122.9.1'}; every command exit0.
- Rust 1.89 minimum (ubuntu-latest): 123 Rust /0 ignored; actual image {'image': 'ubuntu-26', 'version': '20261122.9.1'}; every command exit0.
- Native checks (macos-latest): 124 Rust /0 ignored, 104 tooling /0 skipped; actual image {'image': 'macos-26-arm64', 'version': '20261130.0538.1'}; every command exit0.

| Native host | Actual command | Exit |
| --- | --- | --- |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe fmt --all -- --check` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe check --workspace --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe check --workspace --all-targets --all-features --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe test --workspace --locked` | 0 |
| windows | `C:\Users\runneradmin\.cargo\bin\cargo.exe build --release --locked -p anvilyn-cli` | 0 |
| windows | `C:\hostedtoolcache\windows\Python\3.12.10\x64\python.exe -m unittest discover -s scripts/tests -v` | 0 |
| linux | `/home/runner/.cargo/bin/cargo fmt --all -- --check` | 0 |
| linux | `/home/runner/.cargo/bin/cargo check --workspace --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo check --workspace --all-targets --all-features --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 |
| linux | `/home/runner/.cargo/bin/cargo test --workspace --locked` | 0 |
| linux | `/home/runner/.cargo/bin/cargo build --release --locked -p anvilyn-cli` | 0 |
| linux | `/usr/bin/python -m unittest discover -s scripts/tests -v` | 0 |

| Native host | Immutable artifact ID | Archive SHA256 | Extracted binary SHA256 |
| --- | --- | --- | --- |
| windows | 15694245161 | `58c2fed42f2935f1fe86dcbfddb5a3d631850ff065dc3fb4727cd351ff836b2a` | `1b8fcaec82d9604f5e8f9850607ab807061e33a80c24fbc871249b17d7605b37` |
| linux | 15693112249 | `320b9decfc226efe00d5cc70c3390d11f844c20778ce50d29e52b6bb25e4ead1` | `ccaf3d225d8ffb9212ec376d0b26c59306fa11472ab6f9f0a974e2acc11a55d7` |

Native candidates report exact source and source_dirty=false. Immutable download/ZIP/builder/checksum/payload/source identity passed before extraction; only downloaded extracted binaries were executed. Both new guides and existing notice provenance payloads independently match committed bytes. Version/help/config initialization/Unicode-space paths/lifecycle/MCP/discovery/invocation/denial/confinement/audit/redaction/EOF and native audit permission checks passed. Per-host symlink status/limits are in [actual full evidence](docs/validation/2026-12-03/p1-5/c0388d9/acceptance-summary.json), not generalized to every environment. Windows protected current-user-only audit directory/file DACL, every-ACE/owner/inheritance validation and unchanged insecure-store rejection remain enforced; Linux observes0700/0600. No administrator/SYSTEM/same-SID isolation is claimed.

Hosted strict audit cargo-audit 0.23.0, DB `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`, exit0,0 advisories/warnings/ignores. Source engineering gate exited0 without publication. PR-only dependency review is correctly skipped on push; strict audit actually ran. [Read-only maintainer snapshot](docs/validation/2026-12-03/p1-5/c0388d9/readiness.json) exits1 for disabled private reporting/absent branch controls only; all seven manual reviews remain unreviewed and public_release_ready=false.

## Remaining blockers and P1.6

Release remains blocked on private reporting/notification recipients, conduct contact, effective branch policy, human target-license/contribution review, publisher/provenance identity/custody, independent assurance and intended-client approval. No settings change or identity assignment is authorized. Root MIT and P1.4 notice provenance remain unchanged; zero technical gaps is not legal approval. Funding stays optional/inactive.

P1.6 should obtain owner-led maintainer decisions under appropriate separate authority, qualify unavailable intended clients/platforms and broader invocation/UI/reconnect scenarios, and resolve or explicitly accept client relay-termination evidence limits. New execution authority is deferred. Passing engineering checks grants no permission to publish, sign, tag, deploy or change security settings.

## Additional Gemini availability attempt — BLOCKED by trust policy

The initial absence-only limitation was investigated further using the official [Gemini MCP guide](https://geminicli.com/docs/tools/mcp-server/) and [configuration reference](https://geminicli.com/docs/reference/configuration/). Installed pinned @google/gemini-cli0.72.0 from its public registry into ignored work/p1-5/gemini-tools only, with explicit empty private npm config files, credential-free installer environment and lifecycle scripts disabled. No global client installation/configuration changed. The first npm invocation failed because user/global config pointed to the same /dev/null; separate empty task files resolved that setup error. Original command outputs/exits are retained.

Measured Nodev24.14.1 and Gemini0.72.0; actual version/help exit0 under the same calibrated sandbox. GEMINI_CLI_HOME selected a fresh task-only .gemini configuration. No login, key, model request, server trust bypass or workspace trust override was used. Two actual gemini mcp list commands exited0 but explicitly suppressed configured STDIO servers in the untrusted folder. No observer log, MCP initialization or tool discovery occurred. This is BLOCKED, not successful compatibility; the user forbids security-setting changes, so no trust setting was modified to obtain a connection. Cursor remains unavailable in PATH/inspected standard application folders.

These additional commands ran during the documentation/evidence checkpoint (source_dirty=true); the tested server-binary and observer component hashes independently equal the accepted clean c0388d9 components. They are not misrepresented as clean-source successful integration. [Actual bootstrap/probe/audit evidence](docs/validation/2026-12-03/p1-5/c0388d9/clients/gemini-bootstrap/summary.json) retains exact package integrity metadata/lock, command exits and the policy block. The downloaded package remains local, uncommitted and undistributed; only safe evidence/metadata is versioned.

The declared test-tool dependency-tree npm audit exited0 with no reported vulnerabilities. npm emitted a deprecation/no-longer-supported warning for optional @github/keytar7.10.6; that remains an unresolved validation-tool maintenance concern. Lifecycle scripts stayed disabled, no native keychain installation was enabled, and this audit does not inspect every bundled client dependency or grant supply-chain approval. It does not change the separate clean Cargo/RustSec result or introduce a production dependency. Future Gemini qualification needs separately authorized fixture trust and review of the validation tool; no server/runtime policy is weakened.
