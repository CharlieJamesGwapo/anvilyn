# ANVILYN P1.8 audit resilience acceptance report

Date:2026-12-03 (Asia/Manila).

## Decision

**Local engineering checks: PASS. New-source native execution: PENDING. Intended-client acceptance: PARTIAL / historical P1.5. Public-release readiness: FAIL / human decisions pending.** Unsigned commits/main pushes/native CI authorized. No publishing/signing/tags/deployment/security-setting changes. Historical native results do not validate this new transaction or Windows modes.

## Source identity and implementation

Started clean main `aa16900eed878a6e35a6db15497f133370a2a181`. Preserved existing work without reset/clean/stash/deletion. Local dirty code/tests/examples/tools/workflows digest `a082da7729feac8c2e18147c1a0dd3e5d66e86e9945c52ac57765f120059a041`; release executable SHA256 `b2b2c269762c80f9c469d8849cab54e451dd0a5abe967272a1ef9ec10bf2e042`. Exact clean commit/tree/full inventory and actual runners are added only after execution. Inventory hashes sorted path/type/Git-mode/size/content records; symlinks hash link text without following, ignored work/outputs excluded. Report/evidence docs are outside the code digest.

- Existing-only owner audit health: no Runtime bootstrap, directory/file creation, append, repair or source/config mutation. Requires real Config/Policy/audit_recent, same bounded shared lock, private retained handles, full16MiB maximum scan and4096-byte JSONL metadata records. Strict named objects/string outcomes/known operations/fields/types/duplicates/framing. Reports safe fixed codes/remediation, bytes/raw SHA256/counts/capacity and explicit unassessed scopes; never record contents.
- audit health --archive LABEL verifies a private selected raw snapshot against its private intent. Preserved_snapshot means checksum/size match, including corrupt data; it does not mean valid metadata, authenticated history or completed reset. Active health is separate. Healthy/near_capacity and preserved snapshot checks exit0; missing/busy/insecure/over-limit/invalid/capacity/invalid-request reports exit1. Real config/policy/operation errors use safe stderr; clap usage2 can echo argv, so secrets never belong in argv.
- Explicit audit recover --archive LABEL --expect-sha256 HASH --allow-write: pure label/digest validation before writable existing-file access, configured audit grant plus consent, same one-second exclusive lock. Create-new private exact raw snapshot, flush/readback; create-new private reset-intent receipt, flush; final security, object/bytes/snapshot/strict-receipt verification; then same-object reset and one metadata-only audit_recover success event. Completion response only after write/sync/unlock succeed. No old evidence is deleted or overwritten. Consent/stale/collision/preparation refusals preserve active bytes; partial new files stay as evidence.
- No automatic recovery, contention retry, cleanup, rollback, permission grant/repair or new MCP tool. Existing runtime append handles continue targeting the same object; stop sessions before owner recovery so an in-flight invocation's events do not span archives. Normal Runtime/bootstrap/tail checks remain; the metadata reader additionally rejects previously permissive invalid JSON shapes. Only the explicit owner path writes the reserved recovery event; raw invocation names audit_recover map to unknown.
- Windows normal runtime access remains FILE_GENERIC_READ|FILE_APPEND_DATA; existing-only health gets read access, explicit owner recovery gets read/write access. New snapshot/intent files use exclusive FILE_CREATE with protected current-user-only DACL. Existing objects are never silently secured/repaired. Retained effective identity/owner/ACE/type/reparse/link checks and no delete sharing remain. FFI stays isolated; application unsafe_code forbid unchanged.
- Unix maintenance walks a canonical root through retained nofollow capabilities; private modes/link/object bindings are checked before/after reads. Directory sync reopens a read-capable descriptor relative to the retained directory and verifies identity, because Linux traversal descriptors are O_PATH and cannot be fsynced. Snapshot/intent file sync remains required.
- Reuse existing serde/sha2/fs2; Cargo.lock gains three direct dependency edges, no new registry package/version. Existing candidate payload stays64members by extending current packaged guides.

Operational procedure/limits: [CLI reference](docs/CLI_REFERENCE.md#p18-audit-health-and-owner-recovery), [Windows policy](docs/WINDOWS_AUDIT_SECURITY.md), [security](docs/SECURITY.md), [architecture](docs/ARCHITECTURE.md), [workflow map](docs/WORKFLOW_STRUCTURE.md).

## Actual local validation

[Main commands/counts](docs/validation/2026-12-03/p1-8/local/local-checks.json), [MSRV/lint/cross commands](docs/validation/2026-12-03/p1-8/local/local-additional-checks.json), [security commands](docs/validation/2026-12-03/p1-8/local/security-commands.json), [identity](docs/validation/2026-12-03/p1-8/local/local-identity.json).

macOS ARM64: cargo fmt --all -- --check; cargo check --workspace --locked; all-target/all-feature locked check; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --locked; cargo build --release --locked -p anvilyn-cli; Python tooling. All exit0:192Rust/0ignored,120tooling/0skipped. Rust1.89 all-target compilation and192workspace tests exit0. Actionlint exit0; LinuxGNU all-target and WindowsMSVC strict Clippy exit0 are compilation, not native execution. Local downloaded-binary calibration reports native_github_execution=false.

## Security/functionality matrix

| Input or failure | Actual local result |
| --- | --- |
| Missing storage health/recovery | Existing-only refusal; no audit directory/file created |
| Healthy/full/interior-invalid/unterminated/unknown/duplicate/extra/array/outcome-object records | Full bounded scan, exact statuses, no private content echo |
| Capacity16MiB and90% warning | Distinguished; raw full history preserved by explicit recovery; >16MiB refusal without hash claim |
| No write consent, disabled audit grant, stale digest, unsafe/leading-hyphen inputs | Refused safely, active bytes preserved; valid leading-hyphen label works |
| Private raw corrupt/invalid UTF8 snapshot and intent | Exact original bytes and verified checksum/size; intent never attests completion |
| Existing evidence names, modified snapshot/intent and positional receipt before reset | No overwrite/reset; raw original remains |
| Injected snapshot creation/verification/intent/before-reset failures | Active bytes unchanged, partial new evidence retained |
| Injected after-reset/record-write failures | Error retained, original verified snapshot available; active may be empty/partial |
| Same original digest competing owners | Changed original cannot be reused; exactly one success in the changed-content case |
| Existing writer after reset | Same-object append resumes; earlier archive unchanged |
| Lock contention | One-second bound, no append/evidence creation on refusal |
| Unix modes, hardlinks and directory/active/archive/intent symlinks | Fail closed against actual fixtures; targets unchanged |
| Native independent malformed evidence, body types/duplicates/LF, storage-error-as-success and stderr canary guards | Negative controls rejected |
| Current local actual extracted binary | No-create/grant/consent/stale/corrupt startup denial, private raw preservation, strict intent/event, active/archival health, MCP inspection/audit/EOF and owner-tool non-exposure passed |
| Windows16helper/3storage ACL tests and Linux O_PATH regression | Await native execution; foreign compilation is not a pass |

## Failures, independent review and resolutions

[Original RED/failure outputs](docs/validation/2026-12-03/p1-8/local/README.md) retained with raw/curated hashes. Missing APIs/commands/native guards failed before implementation. Initial macOS temp fixture /var alias violated canonical-root expectations; fixtures now use canonical paths, preserving symlink refusal. --locked refused a new direct dev dependency edge until an offline refresh; package versions unchanged. A fault regression caught snapshot/intent alteration after first verification; final bounded readback immediately before reset now rejects it.

One independent whole-change read-only review found2P1 and4P2 groups. P1: Linux O_PATH directory fsync and permissive positional/object-valued serde shapes. P2: native false inspection success/weak independent JSON evidence; missing native no-create/grant/both-channel/link evidence; leading-hyphen handling and validation ordering; reserved owner-operation spoofing. Parser/receipt/CLI/name/native failures were reproduced RED then corrected; full applicable local suites reran. Linux defect was verified against bundled cap-primitives4.0.3 source and corrected with capability-relative read descriptor plus identity check; its Linux-only old-descriptor-failure/new-success regression still requires native execution. No failing check/finding was suppressed, no security test removed and no production deadline/ACL relaxed. No second review or external assurance is claimed.

Rulings made: use verified private snapshot/intent plus in-place reset under the existing lock to preserve retained runtime handles; cost is explicitly uncertain active state on post-reset failure, with original retained. Keep the authorized existing main checkout and all evidence rather than replace/clean it; cost is local in-progress visibility, bounded by baseline inventory and clean source commits. Review limits—power-loss/hostile same-user/admin and new native API execution—are explicit constraints, not invented approval. No deferred minor finding was reported.

## Security, clients and release readiness

Local strict cargo-audit0.23.0/current RustSec DB `181bf75f2fc981102dbe7e47bd398bf2048cb57d` exit0: zero advisories/warnings/ignored findings. Notices158registry packages/96text blocks/0gaps; technical completeness/integrity true, legal approvalfalse. Read-only maintainer readiness exits1: disabled private vulnerability reporting and absent effective branch controls; all seven human decisions unreviewed. No settings changed.

No newly executed named-client/model/provider session. P1.5 observations remain historical/source/version-scoped and partial: Codex backend scenarios with incomplete relay teardown in one session; Claude discovery/audit, invocation/relay unverified; OpenCodeV1 discovery/shutdown, invocation untested. Cursor unavailable; Gemini default trust blocked; OpenCodeV2/broader UI/model/reconnect/other-client-platform scopes untested. Native protocol tests do not establish universal MCP client compatibility. Optional P1.5 keytar maintenance warning remains outside production dependencies. P1.7 Windows capture corruption was reproduced/corrected in the harness; original historical attribution remains bounded, and current repeated-help controls remain mandatory.

## Limitations, remaining blockers and next milestone

Private snapshots can contain sensitive corrupt bytes. Raw hashes correlate data and do not authenticate history. A schema-valid log is not complete/tamper-evident history. Individual write locks do not span whole tool invocations; pause sessions before recovery. Older binaries may reject the new recovery operation. Insecure/uninspectable/>16MiB stores require owner forensic handling, not automatic repair. The command never deletes/overwrites existing snapshot names or rolls back; errors after reset may leave active empty/partial. Snapshot files and intent were prepared first, but an intent is not completion proof.

File sync is required; POSIX directory sync is requested. Windows directory-entry/power-loss/remote-filesystem durability is not attested; this is not a universally crash-proof backup mechanism. Same-user/admin/SYSTEM and non-cooperating processes remain outside application isolation. No destructive recovery was performed against maintainer/user history—only synthetic fixtures. No independent power-cut/hardware/multi-account assessment, legal/signing/publisher approval or universal secret prevention is claimed.

Remaining release gates: human security/contact/branch/license/contribution/publisher/provenance/assurance/client decisions and external assurance. New source native acceptance remains pending until evidenced below. Recommended P1.9: offline evidence verification across specifically selected snapshots/active history, keeping raw private content out of reports and retaining explicit authenticity limits. No automatic retention deletion or execution grant follows from this recommendation.
