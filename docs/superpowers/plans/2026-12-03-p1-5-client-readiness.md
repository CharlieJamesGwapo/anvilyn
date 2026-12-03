# P1.5 maintainer and intended-client acceptance

Baseline: clean main e2fad7afab26227eb8495803912080fd1ad72a70, P1.4 final native evidence retained. User authorizes modifications, source commits/pushes to main and native CI, forbids publication/signing/tags/deployment/security-setting changes.

## Design and scope

Reuse Rust runtime, audit/ACL/policy and native workflow architecture unchanged. Verify installed Codex CLI, Claude Code and OpenCode in fresh retained synthetic fixtures with an explicit child environment and OS-enforced network/personal-data denial. No provider/model requests, login, global client configuration changes or personal credentials. Cursor/Gemini absence is BLOCKED, not a pass; do not install/authenticate products merely to remove that status.

Existing scratch protocol proxy establishes useful prior evidence but is not versioned/retested and has unbounded observation state. Promote a minimal metadata-only observer/proxy into scripts with strict schemas, bounded observation/output/pending state, no raw argument/content/error/ID retention, exclusive no-link logs and owned-child shutdown. It is verification infrastructure, not a new runtime capability or a default client launch command. Test pure observer redaction/correlation/limits and actual proxy STDIO against the real built server where applicable; do not label unit tests named-client execution.

Use real client entry points: Codex app-server backend direct calls without model turns; Claude bare health/discovery; OpenCode pure health/discovery. Reconnect through independent sessions where possible. Advance invocation/denial/audit/redaction only through real supported no-model client APIs; retain narrower scopes when unavailable. Bind evidence to source revision/inventory and actual release-binary/client digests/versions. Metadata-only pass claims require expected actual tool names and corroborated requests/responses, never client exit0 alone.

Improve maintainer handoff with concrete benign-response/tabletop/onboarding/release-review evidence requirements, version/OS-scoped client acceptance and current readiness snapshots. All human identities, legal/distribution decisions, reporting/branch controls and publisher identity remain pending. No automatic approval switch or settings mutation.

## Execution and gates

- [x] Inspect current code/reports/helpers, installed clients, local schemas/help and authentic primary documentation where needed; preserve all prior work.
- [x] Add observer/proxy redaction, malformed input, unknown values, duplicate IDs, bounds, clean forwarding/shutdown and exclusive-log regressions; observe failures, implement minimally and rerun.
- [x] Prepare isolated current-client probes and OS isolation calibration, run real client sessions and retain sanitized evidence, including failures and unavailable scopes.
- [x] Improve maintainer/client/security/setup/workflow docs and create P1.5 report; keep old client observations historical.
- [x] Full Cargo format/check/all-target/strict Clippy/tests/release, Rust1.89, tooling, Actionlint, current advisory/notice checks and GET-only readiness; no finding waivers.
- [x] Review changes, commit/push main and run exact-source CI/Security/native Ubuntu/Windows; fix genuine failures without weakening controls.
- [ ] Push final report/evidence, independently verify final main and deliver PASS/FAIL/BLOCKED results with source/runner/command/count evidence. No prohibited operations.

## Review focus

Unknown protocol values, nested arbitrary strings and error payloads must not leak through telemetry. Malformed/oversized lines and pending-state overflow cannot silently become successful evidence. Log creation must not overwrite history or follow symlinks. Synthetic client configuration must not reach personal stores or credentials; OS sandbox denial must actually be calibrated. Discovery is not invocation; protocol-only tests are not named-client tests. Human approval remains separate from automated evidence.

## Execution ledger

Eleven observer tests RED→GREEN, actual real-server initialization/early-output-failure cleanup and signal restoration included. Independent review found one P3 stdin closure defect, reproduced by real-Popen stream assertion and fixed; focused11 pass with ResourceWarning as error. Reviewed full local124 Rust/102 tooling, formatting/check/all-target/Clippy/release/MSRV/alternate compilation/Actionlint passed. Strict current audit clean; notices158/96/0; readiness remains exit1 for reporting/branch controls. OS calibration denied reachable-loopback network/protected file read/write with errno1. Current client sessions and hosted exact-source results pending.

Actual-client finding:2fe6843 exact discovery passed three clients, but single-file O_EXCL observation prevented Codex's additional resource transport. Original failures retained; cache-ready wait did not fix it. Add --log-directory with exclusive fresh UUID files, preserve --log exclusivity/no-link controls; two RED→GREEN real-server/history regressions,13 focused pass. Claude audit shutdown observed, relay closing record absent: retain UNVERIFIED scope, do not lower the acceptance assertion.

Corrected clean sourcec0388d9e627abf8d7287a9c9bbca5bc0b1fd61e0 accepted by all required hosted engineering gates and scoped client evidence; human/admin/client qualification remains partial as documented. Final evidence/report-only main is verified independently, without source-code changes or approvals.

Availability decision: investigated the initial Gemini absence through a workspace-only pinned0.72.0 package with scripts disabled and public integrity metadata. Version/help worked; default trust policy blocked real health probes. No security/trust override was authorized or made. This expands availability evidence without claiming compatibility, records documentation-dirty/component-identical scope and retains npm optional keytar deprecation as unresolved. No production dependency/global install.
