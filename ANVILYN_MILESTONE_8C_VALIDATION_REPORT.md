# ANVILYN Milestone 8C and developer-experience validation

Verified 2026-12-03 (Asia/Manila). **Milestone8C engineering/native acceptance and the selected policy/DX increment passed. Public-release readiness remains blocked.** Source acceptance revision: `efc69c2233057a1e60cdd304412550ce9bb8d33d`. A documentation/evidence follow-up records these results without changing crates, scripts, workflows or Cargo.lock; later packages must retain their own exact source hashes.

The owner explicitly authorized commits/pushes of all changes to main, native Linux/Windows CI and failure fixes. Earlier local-only restrictions were superseded. All implementation changes are pushed. No public release, signing, tag, deployment, registry publication or repository settings change occurred. Earlier incomplete/local reports remain available in Git history; they are not current native acceptance evidence.

## Actual workflow results

- [CI 47006819728](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47006819728): passed Linux, macOS and Windows source checks; Rust1.89 minimum jobs passed on Ubuntu and Windows.
- [Native 47006836058](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47006836058): passed actual ubuntu-latest and windows-latest workspace checks, immutable artifact upload/download, integrity/extraction and extracted-binary execution.
- [Security 47006819678](https://github.com/CharlieJamesGwapo/anvilyn/actions/runs/47006819678): strict dependency audit/notice inventory passed. PR-only dependency review was skipped on this main event, not tested against an actual PR.

| Native candidate platform | Rust passed / ignored | Tooling run / skipped | Actual image/version |
| --- | ---: | ---: | --- |
| Linux | 91 / 0 | 77 / 0 | ubuntu26 / 20261122.9.1 |
| Windows | 87 / 0 | 77 / 5 | win25-vs2026 / 20261123.321.1 |

Windows helper preflight: **13 passed,0 ignored**, exit0; storage ACL integration: **3 passed**, exit0. The helper13 are included in the full Windows workspace total and are not counted twice. Privilege-dependent wrong-owner/symlink fixtures actually ran; no UNAVAILABLE outcome was converted into success. Unix-only Rust cases are excluded by target configuration; Windows tooling skips are existing explicit POSIX-only fixtures. Doctests ran with zero cases. Hosted macOS source tests and local macOS validation passed91 Rust tests/77 tooling tests; local tooling had zero skips. Exact commands/counts are retained in the JSON/log evidence.

Native Linux: runner `GitHub Actions 1000004255`, `Linux`/`X64`, OS `7.0.0-1020-azure`, Python `3.14.4`. Native Windows: runner `GitHub Actions 1000004256`, `Windows`/`X64`, OS `2025Server`, Python `3.12.10`. Attempt1; actual job IDs/details and timestamps are in the retained run/job JSON. Main Rust/Cargo toolchain1.100.1; MSRV jobs actually used1.89.0.

## Native binary execution and integrity

- Linux: `anvilyn-0.1.0-linux-x86_64.tar.gz`, SHA-256 `ccb0bad98cbecf2b400c40a209afc92fab949b284db2b072938d1666ee3b0f75`, artifact ID `15673076317`, source_dirty=false.
- Windows: `anvilyn-0.1.0-windows-x86_64.zip`, SHA-256 `25e54b6d6a513dd5c63e6cad26e299ba14e19758b42da3fe254998671e28f3ae`, artifact ID `15673741028`, source_dirty=false.

Both candidates passed builder/upload/download digest identity, checksum sidecar, bounded archive inventory/payload hashes, safe extraction, actual version/help, no-overwrite configuration init, spaces/Unicode configuration paths, doctor/status, startup/shutdown, MCP initialization, exact ten-tool discovery, read-only invocation, permission denial, eleven portable path denials, outside-root/symlink confinement, metadata-only audit/redaction and clean EOF. Both insecure existing audit-directory/file fixtures were refused with storage_error, preserving data/security. Linux permissions were0700/0600. Windows actual owner/protection/every ACE matched the private policy and `private_acl_enforced=true`.

The exact-ID listing and ZIP endpoint are distinct visibility gates. The downloader retries only an explicit endpoint404, at most five bounded requests. It validates the upload ZIP digest, flat two-file inventory, builder archive hash and exact sidecar before writing the fresh destination. Authentication/network/integrity/execution errors are not retried. Raw download bodies/diagnostics are outside uploaded evidence; only sanitized hashes/attempt metadata are retained.

## Windows architecture, security APIs and unsafe boundary

New audit objects receive `O:<effective TokenUser SID>D:P(A;;FA;;;<same SID>)` atomically through handle-relative NtCreateFile FILE_CREATE with OBJ_DONT_REPARSE. Owner is the current effective user; DACL is valid/present/protected/non-null and exactly one explicit unflagged FILE_ALL_ACCESS allow ACE for that SID. There are no extra SYSTEM/Admin/Everyone grants. SYSTEM is permitted only when it is the effective owner itself. Anonymous Logon is explicitly rejected by IsWellKnownSid(WinAnonymousSid). Owner full control supports owner administration; runtime file handles request generic read plus append, omitting overwrite rights.

The new anvilyn-windows-security crate isolates already locked windows-sys0.61.2 SDK calls. Eight application crates retain unsafe_code=forbid. The helper denies unsafe outside its documented FFI module and denies implicit unsafe operations. SDK allocations use LocalFree guards, token buffers/SIDs are bounded/aligned, and File/OwnedHandle close handles. No new registry dependency or runtime PowerShell process was introduced.

Root/directory/file handles remain retained without delete sharing. Existing objects are opened themselves with FILE_OPEN_REPARSE_POINT, never repaired/truncated. GetSecurityInfo, owner/DACL/ACE/SID checks and handle metadata reject unexpected principals/masks/flags/ACE types, missing/null/unprotected ACLs, reparse objects, wrong kinds and audit hardlinks. Storage clones the same file object, acquires its existing OS lock and revalidates before every read/append. Token fallback occurs only for ERROR_NO_TOKEN; other failures fail closed. Audit errors remain redacted storage_error results.

Tests cover creation beneath inheritable broad parent permissions, owner access/append-only behavior/locks, wrong owner, null/empty/broad/inherited/extra/deny ACLs, SYSTEM extra ACE, post-open mutations, reads/writes/reopen refusal unchanged, hardlinks, rename identity pinning, symlinks/dangling targets/junctions, invalid roots, actual SDK failure, anonymous impersonation and concurrency/redaction preservation. Every nonzero SDK ACE flag is rejected; filesystem expectations use independently observed stored ACL state because Windows can normalize or remove inapplicable ACEs. See [Windows audit security](docs/WINDOWS_AUDIT_SECURITY.md) and [Microsoft inheritance semantics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-sesetsecuritydescriptorinfoex).

## Failures preserved and legitimately resolved

1. Baseline566ef52 Windows CI46995805571 failed the protected-DACL requirement against inherited storage. Current native enforcement now passes; baseline logs remain preserved.
2. c34a58e native47002412095: Linux exact artifact listing succeeded but ZIP endpoint returned404. Added bounded404-only content retrieval plus upload/builder/checksum integrity and seven adversarial tests; actual downloaded Linux/Windows acceptance now passes.
3. c34a58e Windows: restrictive ACL fixture reopened a deliberately denied object; retained inspection/restore handles now preserve real state. Anonymous logon identity was incorrectly conflated with SecurityAnonymous impersonation level; real identity/refusal assertions replaced that assumption, and anonymous ownership is now explicitly forbidden.
4. dcbb3e8/e4d8d2f/b988dc4 Windows helper fixtures assumed requested inheritance/propagation flags or an allow ACE survived kernel normalization. The observer now checks actual stored SDDL; persistent flags/empty/unexpected ACLs must be rejected. Separate real SDK descriptors retain all flag rejection tests. No runtime ACE policy was broadened and no security test was ignored.
5. Local artifact-download fixtures initially used the macOS temporary-directory symlink; tests now resolve their synthetic roots while production no-symlink checks remain strict. Original failure output and red/green logs remain in work/m8c.

Superseded interim runs were explicitly cancelled to unblock the latest native run; they are not claimed as passed. Original failed-run logs and source IDs remain retained.

## Cargo, tooling and workflow verification

Native commands all exited0: `cargo fmt --all -- --check`; `cargo check --workspace --locked`; `cargo check --workspace --all-targets --all-features --locked`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo test --workspace --locked`; `cargo build --release --locked -p anvilyn-cli`; `python -m unittest discover -s scripts/tests -v`. MSRV check/all-target/test commands likewise exited0 on real Ubuntu/Windows Rust1.89. Local Actionlint exited0, as did Windows MSVC strict Clippy/MSRV cross-checks and prior Linux/GNU cross-checks; those compilation-only results are separate from actual native execution.

Workflow architecture was documented before changes. CI handles three-platform source validation/MSRV; Security handles strict advisories/inventory and PR dependency review; Native runs actual Ubuntu/Windows executable acceptance and a fast Windows helper preflight; candidate preparation remains exact-revision gated and was not published. Actions stay SHA-pinned, permissions minimal, checkout credentials unpersisted and required failures nonzero. No continue-on-error, secret-bearing fixture or publishing/signing job was added.

## Selected next-generation increment and measurements

`security inspect` and `security explain OPERATION` now use the same deterministic capability evaluator as authorize, with fixed reason codes/text. They validate configured policy without runtime/audit initialization, permission changes, tool execution, raw unknown-input echo or fabricated agent/approval/plugin state. Allowed capability reports still require real resource validation and mandatory audit at invocation. Existing authorization decisions and safe denial errors are preserved by an exhaustive matrix and process regressions.

The no-model tutorial/config and compile-tested Rust policy example work. [CLI reference](docs/CLI_REFERENCE.md) documents actual commands, JSON/exit semantics and unsupported proposals. [Next-generation plan](ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md) supplies product vision, architecture/inventory, DX/CLI/install/example/SDK/MCP/accessibility/performance/governance/migration plans, signature-feature research and P0–P4 stages. Advanced workflow/provider/network/plugin/approval systems remain planned, not implemented.

Actual Apple M1/macOS15.5 warm supervised-process baseline:20 samples/case, two warmups, synthetic32-file project. Median/p95 ms: version5.981/6.665, inspector5.674/5.988, doctor11.972/24.164, inspection24.526/46.746. Separate time-l maximum-RSS medians across five samples/case:1.953/3.516/3.688/3.797MiB. Raw data binds binary SHA63eda0100423ca2f6ece3200234047ac00ad69ad60ce749a506be7294820eeda. This is a dirty development Mac snapshot, not a cross-platform performance guarantee. Isolated policy latency, audit throughput and workflow/concurrency/provider costs remain unmeasured.

## Dependency security, readiness and limitations

Hosted `cargo-audit 0.23.0` strict audit exited0 against RustSec `95ffa3a6ea9f8b8b614bc6c85eff2937f9cc758b`:0 vulnerabilities,0 warnings,no ignored advisories;167 total locked packages/9 workspace/158 registry. Notice coverage matches, legal_approval=false. Existing93 notice blocks were preserved byte-for-byte and two exact-source supplements were added; two winapi GNU notice-text gaps remain. Root MIT licensing/ownership notices were preserved; dual licensing is a proposal requiring human review.

The GET-only maintainer checker remains exit1: private vulnerability reporting disabled, no observed main rules/legacy protection and two notice gaps. Security/conduct recipients, sustainable response ownership, branch-policy approval, final distribution legal review, publisher identity/signing/provenance and independent assurance remain human release gates. Secret scanning/push protection were enabled; funding stays inactive. No setting, contact identity, legal approval or reviewer was invented. Engineering acceptance does not make public_release_ready true.

No named client was newly accepted. Historical macOS Codex0.144.6 direct/discovery/resource/denial, Claude Code2.1.293 discovery and OpenCode1.18.27 V1 discovery remain version/binary scoped. Cursor/Gemini/OpenCodeV2, Linux/Windows named-client and broader interactive/approval flows are unverified. Native protocol tests are not universal client compatibility.

The process is not an OS sandbox. Same-SID attackers/admin/SYSTEM can alter ACLs between checks; ACL validation and I/O are not atomic and open rights are not revoked. Retained handles prevent object substitution but do not certify every filesystem/share/token context. Log history is not signed/tamper-evident. Legacy insecure Windows stores fail closed without automatic repair/history deletion. Only recorded x86_64 native Linux/Windows images and scoped Mac checks were executed; broader architectures, Windows versions, remote/UNC roots and physical devices remain unverified.

## Evidence, changed files and next task

Unmodified source-bound JSON summaries/run/job metadata are in docs/validation/2026-12-03/milestone-8c. Raw command/Windows SDK failure logs and downloaded evidence remain in ignored work/m8c and CI artifacts (14-day artifact retention). Full source file inventory is source-change-inventory.txt. New source includes the isolated Windows helper, readiness/downloader/benchmark tooling, policy explanations, security CLI/tests and examples; modified source includes storage, shared CI/native/package tools and workflows. Plans, tasks, changelog, architecture/security/maintainer/license/signing/install/CLI guides and reports were synchronized. User-facing copies and a metadata/log-only bundle are in outputs; binaries/caches/credentials are excluded.

Recommended next task: close private reporting/notification ownership, branch controls and notice/legal gates under explicit administrative/human decisions; then implement structured doctor findings and fresh intended-client acceptance. No signing, tag, public release artifact, publication or deployment is authorized by successful CI.
