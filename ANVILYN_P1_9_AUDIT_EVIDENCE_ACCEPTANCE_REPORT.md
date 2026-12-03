# ANVILYN P1.9 offline selected audit evidence acceptance

Date: 2026-12-03 (Asia/Manila).

## Decision and source

Local engineering verification **PASS**; native acceptance **PENDING**, never inferred from P1.8. Baseline clean main `a80255f7ad0cfb82fca5b77f5d15a02cbfa1ea96`. Exact dirty source inventory/code digest and accepted clean SHA will be recorded after execution. User authorizes unsigned main commits/push/native CI, prohibits publishing/signing/tags/deploy/security-setting changes. Existing history/work preserved without reset/clean/stash/deletion.

## Functionality and architecture

`audit verify --active --archive LABEL ... --json` explicitly selects 1–16 unique active/recovery sources inside the real configured private store. No default selection/discovery. Active precedes labels in argument order. Strict existing labels:1–32lowercase ASCII/digit/hyphen bytes. Existing active file is required as read-lock/security anchor even archive-only; no arbitrary exported-file import. Real Config/Policy/audit_recent grant before store access. No runtime bootstrap, MCP/client/provider invocation, network, creation, append, reset, repair, cleanup or permission change.

Storage reuses retained read-only private handles, exact existing Windows owner/protected-current-user DACL/type/reparse/link checks, Unix nofollow/mode/link/object binding and existing one-second shared active lock. Whole selected set is read under one lock. Maximum16MiB/source and32MiB total, with remaining bound checked before accepting/reading the next source. Any read/permission/integrity/budget failure withholds all partial results. No new package/version/dependency, Windows API, unsafe block, capability or MCP tool.

Selected archive raw bytes must match strict existing intent receipts (schema/name/size/SHA256/intent), separately from full strict record validation. Shared health/verification scan requires named unique known fields, unsigned64bit integers, known operation/string outcome and LF framing with4096byte record limit. Empty history is structurally valid; full-but-valid history verifies structurally, with write capacity assessed separately by health. Correctly preserved corrupt history has snapshot_integrity=true but invalid_records/verified=false and exit1.

Schema1 safe JSON scope owner_audit_verification: fixed findings/remediation, requested count, ordinal source kind/bytes/valid-invalid counts/snapshot consistency, aggregate checks, explicit bounds/mutation_performed=false/not_assessed. No labels, paths, roots, digests, record bodies, timestamps, operation names or raw exception/parser text. Counts/sizes/kinds still reveal metadata. Verified exit0 only after all checks; structured invalid_request/missing/busy/inspection_limit/insecure_or_unavailable/invalid_records exit1 and clean stderr. Config/grant failures use existing safe stderr1; usage2 can echo argv. No partial successful source summaries on unavailable evidence.

## Verification matrix

- Explicit active/archive/both selections; unique labels/order/count bounds; duplicate/empty/traversal/Windows/hyphen input refusal.
- No-create missing store, required active anchor, unselected corrupt/missing snapshots not discovered.
- Strict full-history invalid arrays/bool integers/object outcomes/duplicate fields/unknown operations/framing, including invalid interior records beyond recent tail.
- Raw corrupt/non-UTF8 snapshot consistency distinguished from metadata success; changed/malformed/missing intent and raw mismatch fail closed.
- Actual 16MiB/source and32MiB aggregate boundaries; one-second lock contention; unavailable evidence never partial success.
- Unchanged evidence/configuration/entry bytes, private output both channels, existing grants enforced. macOS OS-denied network/writes/other-executables test exercises the real CLI, with its scope explicit.
- Unix selected snapshot/intent mode/hardlink/symlink refusal; Windows-native actual post-open snapshot/intent ACL modification tests require failure without data or ACL repair.
- Independent native JSON verifier rejects extra/raw fields, numeric booleans, duplicate fields, false claims and altered remediation. Actual downloaded binaries verify selected active/snapshot history, corrupt-preservation distinction, changed-intent/grant/selection/missing refusals, unchanged bytes and unknown MCP owner-tool refusal.

## Actual results

Local command evidence is retained under ignored work/p1-9 and will be curated into source-bound docs after acceptance. Initial RED: absent CLI subcommand and storage/audit APIs returned101; native independent summary verifier failed because missing. Initial package/workspace suites passed after implementation. Full initial fmt/locked check/all-target/strict Clippy/release checks exit0;205macOS Rust/0ignored and122tooling/0skipped observed. Rust1.89 all-target/all-feature check and205workspace tests, Actionlint, LinuxGNU all-target compile and WindowsMSVC strict Clippy also exited0. Foreign compilation will never be labeled native execution. Local candidate calibration records native_github_execution=false.

Current local strict cargo-audit0.23.0 / RustSec database `181bf75f2fc981102dbe7e47bd398bf2048cb57d`: exit0,0advisories/warnings/ignored findings. Notice inventory:158registry packages,96text blocks,0gaps, technical integrity true; legal approvalfalse. GET-only readiness exits1 for unchanged administrative/human gates (private reporting disabled, absent effective branch controls, seven decisions unreviewed). No settings changed and no approval invented. Native Linux/Windows and macOS CI results remain pending until source-bound evidence is added.

## Review, limitations and release gates

One fresh read-only whole-change review found two important native acceptance gaps (no successful multi-snapshot ordering, no actual held-lock CLI refusal) and three small test/docs defects (missing selected-receipt coverage, CR/typed-operation counter behavior, aggregate-null explanation). Missing native controls and CR count mismatch were reproduced RED and all five corrected in one pass. Real local candidate/harness suite27/27 passed after fixes; the full applicable command bundle reran successfully (205Rust/122tooling,205MSRV,fmt/check/all-target/strictClippy/release/Actionlint/cross compile). No external assurance or second review is implied. Retain every original failing output and legitimate fix. Never relax permissions, remove a failing security test, waive advisory findings or restart workflows to conceal failure.

Rulings: keep verification inside the existing configured private store with active lock anchor (cost: copied snapshots/missing-active forensic import is unsupported); use authorized existing main checkout and retain scratch/evidence (cost: local in-progress visibility until checkpoint). Implementation choices were engineering decisions within the user task, not separate human approvals.

Read-time cooperative checks do not prove record authenticity, complete/tamper-evident history, cross-source chronology, de-duplication, reset completion, future writes, power-loss durability or client connectivity. Same-user/admin/SYSTEM/non-cooperating modification remains outside isolation. No merged timeline, chain/signature, automatic retention deletion or new execution grant. Synthetic tests never recover or alter maintainer/user audit history.

No newly qualified named-client session. Historical P1.5 Codex/Claude/OpenCode observations remain version/source-scoped and partial; Cursor unavailable, Gemini default trust blocked, OpenCodeV2/broader platforms untested. Native STDIO initialization/discovery/invocation/denial/redaction/shutdown verifies the server, not universal client compatibility.

Human security/contact/branch/license/contribution/publisher/provenance/assurance/client release gates remain unresolved. P1.9 is incomplete until exact current source passes native Linux/Windows execution. Recommended P1.10: owner-reviewed private portable evidence bundles with bounded offline verification and explicit import/privacy/authenticity policy; no automatic export, deletion, signing or publication.

Local code/tests/examples/tools/workflows digest `503da83ac929a3d87ee96b76cae5d64fe6a3e8687004d9b85f3e7173dc62624f`. Sorted path/type/Git-mode/size/content inventory hashes symlink text without following; ignored work/outputs are excluded. Full source/accepted clean identities are added only after execution. Local205Rust/122tooling,0ignored/skips; native counts are not inferred.

Final local evidence: [command/count records](docs/validation/2026-12-03/p1-9/local-r3/local-checks.json), [additional checks](docs/validation/2026-12-03/p1-9/local-r3/additional-checks.json), [security](docs/validation/2026-12-03/p1-9/local-r3/security-commands.json), [review/failure provenance](docs/validation/2026-12-03/p1-9/local-r3/README.md). Pre-review local records remain superseded history. All five review findings corrected; no deferred minor and no second review.

## First native CI failure — retained, not accepted

Source22382ae CI47105616213 failed native Linux job144250514990 in existing concurrent_writers_keep_whole_records: a worker unwrapped Store::open while other hot writers could hold its bounded startup-read lock. Exact original TimedOut/one-second failure and full job log retained; [failure provenance](docs/validation/2026-12-03/p1-9/failures/22382ae-linux-startup-contention.json). This source is not accepted, even though its native downloaded Linux job and other checks can pass. The correction prepares four independent handles before parallel writes, keeps every exact80unique-record assertion and the existing bounded append-timeout test driver, and adds forced startup-timeout/no-mutation/reopen coverage. No production timeout, ACL, retry or failure policy changes. The applicable full bundle reruns before corrected-source native execution.

Corrected-source local-r3 full bundle passed:206macOSRust/0ignored,122tooling/0skips,206MSRV, fmt/locked check/all-target/strictClippy/release/Actionlint and foreign compile checks all0. This supersedes205Rust local-r2 counts after the new startup-contention regression. Original failed CI and raw logs remain retained. Await corrected-source native execution; no deadline or security rule changed.
