# Windows audit storage security

Milestone 8C Windows enforcement passed actual native Windows helper/storage tests and downloaded-binary acceptance at efc69c2233057a1e60cdd304412550ce9bb8d33d. The [validation report](../ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md) records exact runs, commands, counts and limitations. Cross-compilation remains a separate, narrower result.

## Policy and object creation

The effective Windows `TokenUser` SID owns `.anvilyn` and `audit.jsonl`. Each new object receives `O:<SID>D:P(A;;FA;;;<SID>)`: a present, protected, non-null DACL with exactly one explicit, unflagged allow ACE granting the current user `FILE_ALL_ACCESS`. There are no additional SYSTEM, Administrators, Everyone, Users or inherited ACEs. If the runtime itself runs as SYSTEM, SYSTEM is that effective user, not an added exception.

Full control lets the owning user administer their own audit objects. Runtime file handles request only generic read and append data; they omit `FILE_WRITE_DATA`. Directory handles request inspection, synchronization and traversal. Handles permit concurrent read/write sharing but omit delete sharing. Other ordinary users are denied by the DACL; this does not restrict an administrator, SYSTEM or a malicious process using the same SID.

The safe capability filesystem API has no Windows creation-descriptor parameter. The isolated `anvilyn-windows-security` crate therefore uses the already locked `windows-sys 0.61.2` bindings. Application crates retain `unsafe_code = "forbid"`. The helper denies unsafe code except in its documented FFI module; no raw pointers/handles cross its public API.

Creation uses `NtCreateFile` with a retained root directory handle, fixed single-component names, `FILE_CREATE`, and an explicit security descriptor. `OBJ_DONT_REPARSE` prevents name parsing from following a redirect during exclusive creation, including dangling directory links. Directory creation uses the documented compatible `FILE_DIRECTORY_FILE` options. On a collision, `FILE_OPEN_REPARSE_POINT` opens the final object itself for inspection, with no creation descriptor and no truncation/repair. Existing objects must satisfy the same policy.

The owner-only descriptor is supplied to the kernel at creation; applying an ACL later would leave an inherited-access interval. No runtime PowerShell, shell, `icacls`, network call or privileged repair operation is used.

## Handle validation and lifetime

`PrivateAudit` owns root, directory and file handles. Storage retains it across clones, uses a clone of that same file object for its existing mutex/file locks, and revalidates security after acquiring the OS lock before either append or recent-record reads.

Validation checks:

- Effective thread token, falling back to the process token only for `ERROR_NO_TOKEN`; other token-query failures are errors. The effective user must still match the captured user.
- Disk object and expected directory/file kind, no reparse attribute, and exactly one hard link for the audit file.
- Owner equals the effective SID; security-descriptor/DACL queries all succeed.
- DACL is present, protected, valid and non-null; exactly one ACE has the expected type, flags, access mask and bounded owner SID. Unexpected deny, inherited, object, callback or additional entries are rejected.

The helper uses SDK-owned allocations with `LocalFree` guards and Rust-owned closeable handles. Token buffers and ACE/SID ranges are bounded and aligned before dereferencing. Every unsafe block records its safety contract. API failures return errors; the audit layer exposes a redacted `storage_error` rather than paths, SIDs, record contents or raw SDK diagnostics.

## Existing stores and failure behavior

Insecure legacy stores are rejected before record I/O. Startup does not change their ownership or DACL, truncate records, copy records elsewhere, or delete history. The same checks run on each read and append, so persistent post-open ACL changes fail closed. Existing size, encoding, JSONL-tail, capacity, redaction, file-lock and concurrency controls remain in place.

A prior v0.1 checkout may have created inherited ACLs. Such a store is not automatically migrated. Stop its runtimes, preserve an owner-approved private backup, inspect the actual owner/DACL and obtain authorization for the exact migration targets. A maintainer must supply an audited migration procedure; this milestone adds no automatic permission-repair command. Do not delete audit history or run a broad recursive ACL reset to bypass the refusal.

## Guarantees and limitations

Retained handles and omitted delete sharing pin the objects used for I/O. File locks coordinate cooperating writers; they do not serialize Windows ACL changes. Security validation plus data I/O is not an atomic Windows transaction. An owner/admin can change a DACL between checks, and rights on previously opened handles are not revoked by a later ACL change. Same-SID attackers, elevated administrators, SYSTEM, compromised kernels/binaries and hostile filesystem servers are outside this privacy claim.

The owner must control the selected project/configuration and its trusted ancestors. A filesystem or security API that cannot establish the required descriptor causes refusal, not a weaker fallback. The recorded Windows Server2025/NTFS runner passed; other filesystems, Windows versions, remote shares and unusual token contexts need independent testing. This is audit-object privacy, not an OS sandbox for agents or the entire process.

## Verification

The Windows helper tests exercise real SDK descriptors, owner/ACE mutations, null/broad/inherited DACLs, hardlinks, reparse points, namespace pinning, token failure, append-only handles and file locks. Storage integration tests independently inspect ACLs through PowerShell and verify that post-open changes block both reads and writes without repair. Privilege-restricted fixture setup fails explicitly as `UNAVAILABLE`; it is not counted as a passed security assertion.

The extracted-binary harness independently inspects owner SID, protected state and every ACE; merely observing inherited permissions no longer passes. It also invokes the binary against insecure directory/file fixtures and checks that data and security are unchanged. The13 helper tests and three storage integrations executed successfully, and the real downloaded binary passed independent ACL/negative-fixture acceptance. Original failures and kernel-normalization fixture corrections are preserved in the report; no nonzero ACE flag was allowed by the runtime.

API contracts: [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile), [OBJECT_ATTRIBUTES](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wudfwdm/ns-wudfwdm-_object_attributes), [GetSecurityInfo](https://learn.microsoft.com/en-us/windows/win32/api/aclapi/nf-aclapi-getsecurityinfo), [DACL inspection](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-getsecuritydescriptordacl), [CreateFile sharing](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew).


The effective-user lookup explicitly rejects the well-known Anonymous Logon SID using `IsWellKnownSid(WinAnonymousSid)`. A queryable anonymous identity is not accepted as the authenticated audit owner, and cannot fall back to process authority. The native impersonation regression requires rejection before access; restored normal identity must still work. This tightens the authenticated-owner requirement without adding a dependency.

## Explicit owner maintenance (P1.8)

Normal PrivateAudit::open still requests FILE_GENERIC_READ|FILE_APPEND_DATA; it gains no overwrite right. Existing-only health requests FILE_GENERIC_READ, while explicit owner recovery requests FILE_GENERIC_READ|FILE_GENERIC_WRITE and never creates a missing audit directory/active file. Snapshot/intent creation uses FILE_CREATE exclusively with the same protected current-user-only security descriptor; collision does not fall back to opening existing data. Archive verification opens read-only. All modes retain no delete sharing and inspect actual retained handles, effective identity, type/reparse/link state, owner and every ACE. No permission repair is performed. Application crates retain unsafe_code forbid; calls stay in the existing isolated FFI module.

Recovery uses the active file lock and in-place reset only after verified/flushed private snapshot+intent. Retained runtime handles continue appending to the active object. The Windows SDK does not supply an atomic descriptor-validation/data-I/O/power-loss transaction; directory-entry durability and hostile same-SID/admin/SYSTEM changes are not attested. Prepared snapshots are retained on all errors; owner must inspect uncertainty after reset. New native tests check read-only/append-only/owner-write modes and actual archive DACL tampering; results require actual Windows execution. See CLI_REFERENCE.md. API references: https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile and https://doc.rust-lang.org/std/fs/struct.File.html.

### P1.9 verification access

Selected verification opens only existing read-capable owner handles. It uses the same active lock anchor and private-file API as health: active, selected snapshot and intent each require the exact protected current-user owner/DACL, retained handles, regular file/no reparse/hardlink and existing object validation. No new Windows API, principal, permission mask, FFI unsafe block or repair operation is introduced. Native Rust tests additionally change actual snapshot/intent ACLs after reader creation and require rejection without data or ACL repair. Native downloaded-binary tests distinguish corrupt preserved bytes from valid records, reject changed intents and retain evidence unchanged. Native execution is required before acceptance; compile checks alone do not prove ACL behavior. Same-SID/admin/SYSTEM/non-cooperating access and filesystem/power-loss durability limitations remain.
