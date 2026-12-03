# Windows audit security boundary

This crate supplies the small unsafe Windows SDK boundary required to create
private audit objects atomically. Application crates retain their workspace
`unsafe_code = "forbid"`; this crate denies unsafe outside its `ffi` module and
denies implicit unsafe operations inside unsafe functions.

`PrivateAudit::open` retains root, directory and file handles without delete
sharing. The two literal descendant names are opened relative to those handles
using `NtCreateFile`. Creation receives an explicit owner-only protected DACL:
`O:<effective TokenUser SID>D:P(A;;FA;;;<same SID>)`. Existing objects are never
repaired, truncated, or read while opening. The file handle grants generic read
and append access, without overwrite access, for Windows byte-range locking.

`verify` queries the retained handles and current effective identity again. It
requires disk objects, matching directory/file types, no reparse attribute, one
file link, the same owner SID, and exactly one non-inherited, unflagged ordinary
allow ACE granting the owner `FILE_ALL_ACCESS` in a present protected non-null
DACL. Callers must invoke it under their operation lock before every read/write.
The safe `file()` accessor intentionally leaves storage, capacity checks, JSONL
validation and process locking to the application storage crate.

The security model excludes malicious processes with the same Windows SID,
administrators and SYSTEM. Those identities can change DACLs between inspection
and I/O, and Windows does not revoke access already granted to open handles.
ACL revalidation detects persistent tampering; it is not an atomic ACL-and-I/O
transaction. No PowerShell or other child process is used by this crate.

SDK contracts:

- [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
- [GetSecurityInfo](https://learn.microsoft.com/en-us/windows/win32/api/aclapi/nf-aclapi-getsecurityinfo)
- [Protected DACL control](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-control)
- [File handle sharing](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)

The Windows tests use actual SDK ACL, owner, junction and symlink fixtures.
Wrong-owner and symlink setup fail explicitly with `UNAVAILABLE` when Windows
denies necessary ownership assignment or symlink privilege, so an unexercised
case cannot count as passing enforcement. Cross-target checking
compiles those tests but does not execute or establish Windows enforcement.
