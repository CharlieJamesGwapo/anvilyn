# ANVILYN P1.3 native security acceptance report

Date:2026-12-03 (Asia/Manila). Repository: CharlieJamesGwapo/anvilyn.

## Acceptance decision

**Overall: BLOCKED — P1.3 is incomplete.** Fresh macOS execution and all available required local/foreign-target checks passed, but current-source native Linux and Windows execution could not be performed within the authorized environments. No hosted/source upload was authorized or attempted. Compilation is not native execution and successful old CI is not acceptance of dirty P1.1/P1.2 source.

| Gate | Status | Actual scope |
| --- | --- | --- |
| Preserve/audit exact current source | PASS | All180 prior P1.2 file contents matched on inspection; mode-aware inventory captured; no code/test/example/dependency/workflow change |
| Required Cargo/MSRV/tooling/Actionlint | PASS | Fresh finalized-checkout execution on actual macOS15.5 arm64;124 Rust and77 tooling cases |
| Optimized executable contract checks | PASS | Nine additional local cases; actual reports/exits/unchanged config, separate from Rust/tooling counts |
| Strict current-database dependency audit | PASS | cargo-audit0.23.0, zero advisory findings/warnings/ignored advisories |
| Linux/Windows foreign-target checks | PASS | Compile/lint only; no foreign binaries executed |
| Native Linux exact-source execution | BLOCKED | No usable authorized route identified; no source upload permitted |
| Native Windows Doctor/simulation/ACL/storage execution | BLOCKED | Same limitation; Windows-only cases not passed or silently counted as skipped |
| Downloaded current binary on native hosted Linux/Windows | BLOCKED | No current-source hosted candidate exists; no upload/download workflow dispatched |
| Maintainer readiness | FAIL | Read-only checker exited1: private reporting, branch controls and two collected-notice-text gaps |
| Human legal/security/contact/signing decisions | BLOCKED | Still unreviewed; no identity or approval invented |

No newly identified product-code defect required a change in this continuation. The actual documentation defect corrected was stale workflow text claiming current commit/push authority. No security control, test, workflow permission, dependency or implementation was weakened to obtain a pass. This is source inspection and maintainer testing, not an external security audit.

## Exact source revision and reproducible inventory

- Branch: `main`; starting/final HEAD: `9450d4feb68bae99f17836f4b5fdf40ac89729ec`. Remote main was checked read-only and still matched that revision. There is **no new commit SHA** identifying the local features.
- Starting tree:33 modified/untracked paths, empty index. Final tree:34 modified/untracked paths, empty index; the additional dirty tracked path is docs/WORKFLOW_STRUCTURE.md. All prior files remain present.
- All180 file contents in the prior P1.2 final-source manifest matched before edits (`baseline-comparison.json`, changes_from_p1_2_manifest=[]). This is a verified content comparison, not an assumption. The old inventory did not record current file modes; its aggregate is not compared directly with this new scheme.
- Starting full inventory digest: `7582ed0ffd57c2ca20ba8a87e382fd74d7033e300bd789c64d8ee1b4ed23da38`.
- Final full inventory digest: `f794923e17c34e945b5df6317870a5d9d01dfea426f38e2bb46b892e2a30e828`. Only11 documentation files changed during P1.3; no preexisting source, test, example, manifest, script or workflow was rewritten.
- **Code/examples digest, identical before and after checks/docs:** `bc9dca2ffb3c9b22ad4847be3778b4b1b9e3905a615892e2183d2ad184e5845c`.
- Actual optimized executable SHA256: `d8694de0ef7fa113b0c0692bcf37c4bce15f830579530d3283bd1cf7144abe92`. It remained the same compiled bytes as the previous source because product implementation did not change; this round still reran the required commands and executable checks rather than borrowing previous results.

The [source inventory](ANVILYN_P1_3_SOURCE_INVENTORY.json) contains each path, file/link kind, Git-style mode, byte count and SHA256. Link text is hashed without following a symlink. Paths come from `git ls-files --cached --others --exclude-standard -z`, sorted/deduplicated. Regular files use100755 when owner-executable, otherwise100644; links use120000. Hashes are SHA256 over bytes. Aggregate digests use `sha256(json.dumps(records,sort_keys=True,separators=(',',':'),ensure_ascii=True).encode('ascii'))`. The code/examples subset includes crates/, scripts/, examples/, .github/workflows/, Cargo.toml, Cargo.lock, rust-toolchain.toml and .gitattributes. Ignored work/outputs and .git are excluded. Reproduction script: `python3 work/p1-3-validation/inventory.py`.

Final source was frozen after the documentation updates, inventoried, then all required Cargo/MSRV/target/tooling/Actionlint checks were repeated (`run_final_source_checks.py`, exit0). Recorded file hashes/code identity are checked again after report generation. These dirty-tree identities cannot be replaced by the historical HEAD when seeking future native acceptance. Hashes identify bytes, not authenticity, signing or release approval.

## Architecture/security review

Reviewed P1.1/P1.2 reports, actual Doctor and simulation modules/tests/examples, shared policy constructor/evaluator/confined reader, configuration loader, owner CLI dispatch/error/exit behavior, MCP server/STDIO lifecycle, bounded metadata-only audit/storage paths, Windows helper boundary, packaging tests and CI/security/native/MSRV workflow map.

Doctor uses existing strict config/policy and Runtime initialization/shutdown. Findings/errors use fixed text and safe codes; no raw config/path/environment/SDK detail is interpolated. It retains normal private audit startup/stop writes, rejects invalid/insecure/corrupt stores without repair, and forces readinessfalse if shutdown audit persistence fails. Successful healthready is an initialization snapshot, not a running daemon. Git discovery is optional candidate presence only; no Git program executes during Doctor and no named-client connection/advisory check is implied.

Simulation dispatch returns before Runtime construction. The CLI requires a real config, accepts at most64KiB input and uses the existing confined/no-follow/nonblocking Policy reader or bounded stdin. The strict object-only schema rejects unknown/duplicate fields and arbitrary executable/argument/approval declarations. Policy::simulate validates1–128 steps/1–64 lowercase-ASCII-or-underscore names, then uses the same explain_capability decision as authorize. No second rules engine, grant, MCP/tool/Git execution, explicit network request or application filesystem write is present. Unknown names are null/fixed-denial output. Config/root/resource/integration/audit checks remain distinct from a simulated capability allow.

There is no approval engine: supported read-only tools require no approval; unknown/sensitive operations remain denied. No valid approval-required execution case can be asserted. Require-before-write/execute config flags remain mandatory and cannot be disabled; those flags are not a durable approval lifecycle. Reports explicitly mark approval_model=not_implemented and approval_granted=false. Config/permission changes are never applied from remediation.

MCP serving uses the actual authorization/audit path, bounded transport/input/concurrency and fixed tool ceiling. Logging is directed to stderr, stdout is protocol-only. CLI --json errors use the existing safe code/message; normal usage errors remain2. Doctor failed diagnoses add structured stdout and exit1. Simulation completed denials print a report plus safe stderr error/exit1; invalid inputs/configs exit1 without partial decisions. Security inspection/explanation can exit0 for an explained denial; that is intentionally different from simulation acceptance.

## Actual native environments and runner information

**macOS: native execution verified locally.** Host `macOS-15.5-arm64-arm-64bit`, architecturearm64, Python3.9.6, not a GitHub runner. Actual compiler outputs:

- `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- `rustc 1.89.0 (29483883e 2025-08-04)`.

No GitHub job/run/image identity is claimed for local checks. Work/cargo selects the project-local Cargo/Rustup homes; actual absolute argv and durable logs are retained. Code, test and example files stayed unchanged across the checks.

**Linux and Windows: BLOCKED for native execution.** Bounded checks found none of docker/podman/qemu-system-x86_64/multipass/limactl/colima/prlctl/vmrun/VBoxManage/pwsh on PATH or at the checked exact /opt/homebrew/bin and /usr/local/bin paths. No matching Docker/UTM/Parallels/VMware/VirtualBox/OrbStack application was found under /Applications. This is not a claim that no VM exists anywhere; no usable authorized route was identified.

`gh auth status` exited0 (credential-related text intentionally not retained). Read-only `gh api repos/CharlieJamesGwapo/anvilyn/actions/runners` exited0, total_count0 self-hosted runners. GitHub-hosted Ubuntu/Windows workflows would require the changed source to be uploaded; the current instructions explicitly forbid that. No dispatch against older main was used to simulate acceptance. Current-source Linux/Windows runner OS/image, command exits and test counts are therefore unavailable, not fabricated0/pass values. Evidence: native-environments.json.

## Required commands and exact outcomes

Run directory: this existing ANVILYN checkout. Displayed work/cargo is the exact local wrapper; JSON evidence retains its absolute invocation path. Main evidence is final-source-local/checks.json and sibling output logs, plus final-source-checks/checks.json and sibling logs. The entire outer runner exited0. Earlier fresh runs are retained separately in final-local/final-checks, not used to hide subsequent failures.

| Command | Result |
| --- | --- |
| `work/cargo fmt --all -- --check` | PASS; exit0 |
| `work/cargo check --workspace --locked` | PASS; exit0 |
| `work/cargo check --workspace --all-targets --all-features --locked` | PASS; exit0 |
| `work/cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS; exit0 |
| `work/cargo test --workspace --locked` | PASS; exit0;124 passed,0 ignored |
| `work/cargo build --release --locked -p anvilyn-cli` | PASS; exit0 |
| `/Library/Developer/CommandLineTools/usr/bin/python3 -m unittest discover -s scripts/tests -v` | PASS; exit0;77 passed,0 skipped |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked` | PASS; exit0 |
| `work/cargo +1.89.0 test --workspace --locked` | PASS; exit0;124 passed,0 ignored |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-unknown-linux-gnu` | PASS; exit0; compilation/lint only |
| `work/cargo clippy --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` | PASS; exit0; compilation/lint only |
| `work/cargo check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-gnu` | PASS; exit0; compilation/lint only |
| `work/cargo +1.89.0 check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-msvc` | PASS; exit0; compilation/lint only |
| `work/release-tools/actionlint -color` | PASS; exit0 |

Primary and MSRV workspace runs each passed124 with0 ignored; these are separate reruns, not248 unique tests. Doctest invocations passed with **zero cases**. Tooling passed77 with0 skips on this Mac. Platform-cfg-excluded Windows cases are **not** passed tests or ignored tests. Linux GNU/Windows GNU/MSVC checks are compilation/lint only.

The actual local optimized executable also passed `python3 work/p1-3-validation/executable_acceptance.py` (exit0):nine cases,0 failures. Original per-case argv, stdout/stderr, exits and assertions are in executable-contracts.json, sibling logs and the retained script/projects. They are additional contract executions, not added Rust tests. The nine cases are doctor-pass, doctor-warn, doctor-malformed, doctor-invalid-policy, simulate-allow, simulate-repeat, simulate-deny, simulate-array and simulate-oversized. Controlled denial/invalid cases correctly exit1; this is expected success for the negative test, not an ignored failure.

## Policy simulation security matrix

All PASS entries below describe actual local Mac execution/source scope. Native Linux/Windows execution for every row remains BLOCKED.

| Requirement | Status | Evidence / actual result |
| --- | --- | --- |
| Allowed decisions | PASS | Actual two-tool example returns allowed2/denied0/approval_required0, exit0; API literal known-tool/parity tests passed |
| Denied/missing grants/read/Git switches | PASS | API restrictions and CLI stdin-read-disabled tests passed; optimized deny case returns denied3/exit1 without changing config |
| Approval-required transition | BLOCKED | No approval engine/supported sensitive execution operation exists; no genuine transition could run. Count0 is not evidence of an approval |
| No approval bypass/grants | PASS | Claimed approval fields/disabled mandatory flags rejected; unsupported shell/write/network requests denied; approval_grantedfalse |
| Unknown capabilities | PASS | Unknown output capabilitynull/fixed unknown_capability; synthetic sensitive input not echoed |
| Invalid/malformed/conflicting policies | PASS | Existing process tests reject malformed TOML, invalid glob, duplicate/unknown grants and escalated authority; no repair/audit creation |
| Invalid workflows/schema/object enforcement | PASS | Both root-array/step-array regressions and unknown/duplicate/type/trailing/deep JSON tests reran; optimized positional array exits1 with invalid_input/no partial report |
| Oversized input and step/name bounds | PASS |64KiB and128-step boundaries accepted; overflow/129-step/oversized name rejected; optimized65537-byte stdin rejected |
| Stable JSON and exits | PASS | Repeated identical JSON bytes and documented0/1/2 behavior; completed denial differs from parse/config error |
| Secret redaction | PASS | Current real process/API tests and optimized synthetic unknown/malformed cases expose no marker/config/path/env values |
| No filesystem mutation | PASS | Actual example/config/JSON and corrupt audit preservation tests; optimized simulation fixture membership/contents unchanged, no audit created |
| No tool/MCP/other-program execution | PASS | Dispatch/source audit plus real no-audit cases and macOS OS-denied write/network/fork/other-exec harness; no Runtime/MCP connection is started |
| No explicit network requests | PASS | Same actual sandbox-denied-network harness and inspected no-network call path, scoped to local test roots; not exhaustive traffic observation on network-mounted roots |
| Confinement/symlink/FIFO/read limits | PASS | Existing real traversal/Windows-shaped path/exclusion/no-follow/FIFO/bounds regressions passed on Mac |
| Resource access/real execution success | BLOCKED | Deliberately not simulated; actual invocation must reauthorize and validate resources/args/audit/integrations |

Four simulation API and16 simulation process cases are included in124. The prior P1.2 positional-array defect is already fixed in this exact source and its regressions reran; no new defect or control relaxation was introduced here. The macOS sandbox is test infrastructure, not product sandboxing.

## Doctor diagnostics matrix

| Requirement | Status | Evidence / actual scope |
| --- | --- | --- |
| Valid structured findings/schema/platform selection | PASS | Optimized pass case schema1/summaryPASS/tools2; real macos/aarch64/private_unix_modes selection; runtime stopped after ready initialization |
| Unique finding codes/status/severity/counters | PASS | Nine-case harness checks unique ids, PASS/info/WARN/warning/FAIL/error and counters matching actual findings; existing aggregation tests reran |
| Remediation and no automatic repair | PASS | Actual checked findings contain fixed nonempty description/why/remediation and action flag; config bytes unchanged. Existing insecure-store mode/history tests prove no permission repair |
| WARN is an intentional optional/narrow-policy state | PASS | Empty allowlist reports WARN/tools0/exit0 without grants; owner-disabled Git is not_required and not searched |
| Unavailable checks explicit | PASS | Current reports list named MCP clients, external servers, advisories, Git version/repository compatibility, tool execution and providers as not_assessed; no connectivity PASS is invented |
| Malformed configuration and policy errors | PASS | Optimized malformed-config and invalid-policy cases return structuredFAIL/safe error/exit1 and create no audit; current Rust process cases also passed |
| Redacted errors | PASS | Real malformed/corrupt/config/environment marker regressions and optimized synthetic input produce only safe codes/fixed text |
| Corrupt/insecure/full audit lifecycle | PASS | Actual Mac preservation/insecure0644 and startup-fits/shutdown-full tests reran; latter forces readyfalse and preserves prior/startup evidence |
| No Git execution | PASS | Existing external fake candidate marker remains absent; candidate presence does not assert version/metadata usability |
| Missing optional Git on Windows | BLOCKED | Windows-only case compiled but not executed; Unix trusted resolver includes /usr/bin, so an empty PATH is not a valid absence test here |
| Unsupported backend/environment execution | BLOCKED | No unsupported native host was available; source inspection sees explicit unsupported backend warning, but that branch was not executed/certified |
| Named clients/dependency advisories/integration availability | BLOCKED | Deliberately outside Doctor's checks; they remain not_assessed rather than false passes |

Eleven Doctor process and two Doctor unit cases ran within124. Doctor still creates/appends private runtime lifecycle audit records; it is not a no-write simulator. No repair command was added. Successful healthready describes initialization, not a live daemon; shutdown persistence failure overrides readiness as documented.

## MCP and executable/archive verification

The77 tooling tests include actual local optimized candidate extraction/smoke, archive/checksum/content-hash preflight, version/Doctor, MCP STDIO initialization/discovery/invocation, traversal denial, synthetic-secret redaction and EOF shutdown. The workspace also reran real STDIO integration/lifecycle/confinement/audit tests. `test_native_cli_candidate_extraction_and_smoke` passed rather than skipped. These are local fixture-built/extracted candidates, **not downloaded current-source GitHub artifacts** or public release acceptance.

| Integration | Current evidence | Status |
| --- | --- | --- |
| Actual ANVILYN MCP STDIO protocol harness on Mac | Current optimized-binary/workspace tests, discovery/invocation/denial/redaction/clean shutdown and protocol-only stdout | PASS, scoped local execution |
| OpenAI CodexCLI0.144.6 | Prior version-scoped discovery/resource/invocation/denial observations in CLIENT_VALIDATION; no new named-client run | BLOCKED / not newly verified |
| ClaudeCode2.1.293 | Historical discovery only; no new model/UI/client acceptance | BLOCKED / not newly verified |
| OpenCode1.18.27 | Historical discovery only; no new named-client acceptance | BLOCKED / not newly verified |
| Cursor / GeminiCLI | No acceptance evidence for intended versions | BLOCKED / untested |
| Linux/Windows protocol/named clients for current source | No native current-source environment | BLOCKED |

These labels do not claim each client is broken or unavailable; no new compatibility execution was performed. No client credential/personal configuration was modified, and universal MCP compatibility is not asserted.

## Security audit and governance outcomes

Actual fresh audit/metadata/governance/compiler commands are below; full absolute argv, exits and original output are in security-checks.json and named stdout/stderr files. Public advisory DB fetch downloads external data; it does not upload project source. No advisory/warning/maintenance finding was ignored, suppressed or downgraded.

| Command | Result |
| --- | --- |
| `git clone --depth 1 https://github.com/RustSec/advisory-db.git work/p1-3-validation/advisory-db` | PASS; exit0 |
| `work/native-validation/security-tools/bin/cargo-audit --version` | PASS; exit0 |
| `work/native-validation/security-tools/bin/cargo-audit audit --db work/p1-3-validation/advisory-db --file Cargo.lock --no-fetch --json --deny warnings` | PASS; exit0 |
| `work/cargo metadata --format-version 1 --locked --offline` | PASS; exit0 |
| `python3 scripts/check_notices.py --metadata work/p1-3-validation/metadata.stdout` | PASS; exit0 |
| `python3 scripts/maintainer_readiness.py --repository CharlieJamesGwapo/anvilyn --root /Users/a1234/Documents/Codex/2026-12-03/first-execution-sequence-1-initialize-repository` | FAIL; exit1 |
| `rustup run 1.100.1 rustc --version` | PASS; exit0 |
| `rustup run 1.89.0 rustc --version` | PASS; exit0 |

Audit tool: `cargo-audit 0.23.0`. Fresh fetched DB commit95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b;1596 advisory entries;167 lockfile packages; vulnerabilitiescount0/foundfalse; warnings{}; ignorelist[]. These are point-in-time known-advisory results, not proof of vulnerability absence or independent review.

Notice inventory covers158 registry packages plus nine workspace packages; coverage_matchestrue but legal_approvalfalse. Collected texts remain missing for winapi-i686-pc-windows-gnu 0.4.0 and winapi-x86_64-pc-windows-gnu 0.4.0. **Package coverage PASS; notice completeness/release readiness FAIL**. Unchanged root MIT license and metadata do not invent legal/distribution approval.

Read-only maintainer readiness is **FAIL**, exit1/public_release_readyfalse:

- GitHub private vulnerability reporting remains disabled.
- No effective branch rules/legacy protection were observed on main; required-check/review/bypass/admin policy is not established.
- Two collected notice-text gaps remain.
- Security responders and private conduct contact remain unreviewed/pending. No contact invented.
- Human license/third-party-distribution review, publisher/signing/provenance/custody decisions, independent security assurance and intended-client acceptance remain unreviewed.
- Secret scanning and push protection were observed enabled; funding inactive. These observations do not close other gates.

No repository security/branch settings changed. Successful code/advisory tests do not turn the failed readiness command into a pass.

## Historical CI references

Fresh read-only gh run lookup exited0 and confirmed:

- [Native downloaded-artifact verification run47008513823](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008513823): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.
- [CI run47008482968](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482968): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.
- [Security run47008482945](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47008482945): completed/success at `9450d4feb68bae99f17836f4b5fdf40ac89729ec`.

These runners accepted the historical committed base, not this dirty source. Current-source Linux/Windows runner image/build/ACL results do not exist and cannot be inferred. Workflows remain separate CI/security/native/MSRV, use their existing immutable references and least privilege, and Actionlint passed. No workflow was dispatched, edited or set to continue-on-error. docs/WORKFLOW_STRUCTURE now states the actual local-only authorization.

## Files changed and evidence retained

Only documentation changed in this P1.3 continuation:

- `CHANGELOG.md`
- `IMPLEMENTATION_PLAN.md`
- `TASKS.md`
- `docs/ARCHITECTURE.md`
- `docs/CLI_REFERENCE.md`
- `docs/DEVELOPMENT_LOG.md`
- `docs/DOCTOR.md`
- `docs/INSTALLATION.md`
- `docs/POLICY_SIMULATION.md`
- `docs/SECURITY.md`
- `docs/WORKFLOW_STRUCTURE.md`

Existing uncommitted/untracked implementation remained present and unchanged, including both feature modules/tests/examples, manifests, lockfile, scripts and workflows. The standalone ignored validation scripts/inventories/logs/contracts live in work/p1-3-validation; the requested report and inventory live under outputs. No project commits, index changes, pushes, tags, signing, publication, external artifact/source upload or deployment occurred. Existing tests may create their own synthetic local Git fixtures; they do not commit this project.

Exact starting/final status, original diff and source records are in starting-source.json, starting-diff.patch, final-source.json and preservation-check.json. The prior P1.1/P1.2 report identities are retained in prior-report-identities.json; reports were not rewritten to fabricate fresh acceptance. No files were reset, stashed, cleaned or discarded.

## Known limitations and next milestone

The application retains the launching account's OS rights; application policy is not an OS sandbox or protection from equivalent-user/admin processes. Audit privacy and fail-closed checks are not independently anchored tamper evidence. Filesystem reads can update OS access metadata and trigger OS network activity on owner-selected network mounts; use local roots/inputs for offline requirements. No measured performance/memory/concurrency claim is added by this validation task.

Simulation covers capability gates only, not actual arguments/resources, dependency ordering, workflow execution, durable approvals, integrations or runtime readiness. Doctor checks its own initialization and records audit state; it does not certify named clients, signatures, live dependencies or every OS/filesystem. Unsupported/native-only cases are explicitly unverified above. Legal, authenticity/signing and public release approval remain separate from integrity hashes and CI.

**Next work remains the unclosed P1.3 native gates.** Obtain explicit authorization for a legitimate exact-source native route, then run full Linux/Windows workspace/tooling/Doctor/simulation/CLI and Windows helper/storage ACL tests plus downloaded/extracted-binary protocol checks. Record actual source identity, runner/image, compiler, argv/exits/counts/skips and fix observed defects without weakening assertions.

Recommended **P1.4: native execution enablement and maintainer acceptance**, after or alongside completing those gates under explicit authorization. Verify private reporting/responders/conduct route and effective branch/check policy, finish the two notice texts with human license review, and scope intended-client acceptance. Do not add another execution/approval feature, publish or sign merely because local tests passed. Until both native platforms are evidenced, P1.3 remains BLOCKED/incomplete.

## Final verification

All recorded source files/types/modes/digests and Git status remained unchanged after the finalized-source checks. All prior source paths remain present. 70 local Markdown links resolved with zero missing targets; git diff --check exited0; index empty, HEAD and read-only remote main unchanged. Inventory JSON file SHA256: 985c2ea004173d174c42dfea20cbaa051733f2fc38bc6544f584bf9682771f38 (distinct from its canonical-record aggregate). Evidence: work/p1-3-validation/final-verification.json. Overall acceptance remains BLOCKED; no native result was inferred.
