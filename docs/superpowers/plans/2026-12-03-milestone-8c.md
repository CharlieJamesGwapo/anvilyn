# Milestone 8C implementation plan

> Authorization update, 2026-12-03: the owner now authorizes committing/pushing all project changes to main and running native Linux/Windows CI, including fixes and validation evidence. This supersedes the local-only restriction described below. Publishing, signing, tagging and deployment remain prohibited. Native results for the new committed source are pending; earlier evidence retains its recorded scope.

> For agentic workers: execute the authorized implementation task by task, tests before implementation; independent API/security review and maintainer work may run concurrently.

**Goal:** enforce private Windows audit storage, prepare verifiable maintainer readiness, and validate the authorized local work without publication, signing or deployment.

**Architecture:** application crates retain unsafe-code prohibition. A narrowly scoped Windows-only helper uses the already locked windows-sys bindings for atomic security-descriptor creation and handle-based inspection. The storage crate keeps its Unix implementation; on Windows it retains the helper's anchored directory/file handles and revalidates their policy under the storage locks before reading/appending.

**Policy:** current TokenUser SID is owner and sole explicit FILE_ALL_ACCESS allow ACE, zero ACE flags, protected/present non-null DACL. No inherited entries, broad groups, or automatic repair of existing data. New objects receive the descriptor at creation. Existing insecure, reparse, non-disk/wrong-kind or hard-linked audit files fail closed. Privileged administrators/backup access and malicious processes with the same identity are outside the isolation claim.

## Stages and checks

1. Inspect/reconcile baseline8e2d345 and Win32 API contracts. Check actual repository state and native8B evidence. Record the chosen policy and narrow unsafe boundary.
2. Add Windows helper tests first: exact private ACL on fresh/reopened stores; insecure existing directory/file, null/inherited/broad ACL, owner mismatch, reparse/hardlink and post-open ACL tamper rejection; data unchanged on failure. Observe failures on a native Windows runner before accepting implementation results. Implement `PrivateAudit::open(&Path) -> io::Result<Self>`, `file(&self) -> &File`, `verify(&self) -> io::Result<()>` with atomic descriptor creation and retained no-delete-share handles.
3. Integrate storage with tests: new private storage works; `append`/`recent` fail after ACL changes; no writes/reads before checks; preserve concurrency, bounded logs and existing Unix semantics. Run fmt/check/strict Clippy/test locally and Windows-target compilation before hosted execution.
4. Extend native extracted-binary acceptance to require protected owner-only DACLs, reject preexisting insecure fixtures without changes, and retain ACL observations. Add meaningful harness regression tests.
5. Maintainer readiness: read-only checker with deterministic fixtures, explicit actual settings and manual gates; disclosure/contact/funding/license/signing guides. Verify actual GitHub settings and published-source notice provenance where possible; no invented legal/human/security approval. Named contacts and signing identity remain owner inputs.
6. Refresh dependency/notice inventory if the target helper changes package metadata. Run strict audit and workflow lint. Independent review of security boundary and fail-closed cases before source publication.
7. Keep all implementation changes local and uncommitted under the latest owner instruction. Run available local/cross-target checks and inspect already-started baseline CI; retain source revision plus dirty-diff identity for local checks. Do not claim hosted success for unuploaded source. Native acceptance remains incomplete if no authorized native environment can execute it. Update all reports and state the blocker. No commits, pushes, source uploads, settings changes, public release, signing or deployment.

## Review focus

- Descriptor must be applied atomically; no inherited-access window before the first append.
- All ACL/owner/handle/type/link queries fail closed; no NULL DACL or unknown ACE accepted.
- Namespace protection uses anchored handles and no delete sharing, not pathname-only ACL changes.
- Existing legacy stores remain untouched and require deliberate owner migration outside automatic startup.
- Native evidence must verify actual binary permissions and negative cases; settings observations cannot imply completed human review.

## Authorization amendment

Latest owner message expressly revokes previous commit/push authority and requires all subsequent changes local/uncommitted. Test-spec commit566ef52 and its push began under the earlier explicit authorization and completed before this amendment was processed. Do not reset/rewrite that history or perform further remote mutations.
