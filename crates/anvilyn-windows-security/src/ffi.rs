//! The Windows SDK boundary. Every pointer is local, SDK-owned, or borrowed
//! from a live owned handle. No caller can provide raw pointers or handles.

use std::{
    fs::{File, OpenOptions},
    io,
    mem::{offset_of, size_of},
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::{
    Wdk::{
        Foundation::OBJECT_ATTRIBUTES,
        Storage::FileSystem::{
            FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN,
            FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT, NtCreateFile,
        },
    },
    Win32::{
        Foundation::{
            ERROR_INSUFFICIENT_BUFFER, ERROR_NO_TOKEN, LocalFree, OBJ_CASE_INSENSITIVE,
            OBJ_DONT_REPARSE, RtlNtStatusToDosError, STATUS_OBJECT_NAME_COLLISION, STATUS_SUCCESS,
            UNICODE_STRING,
        },
        Security::{
            ACCESS_ALLOWED_ACE, ACE_HEADER, ACL,
            Authorization::{
                ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
                GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
            },
            DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetLengthSid,
            GetSecurityDescriptorControl, GetSecurityDescriptorDacl, GetTokenInformation,
            IsValidAcl, IsValidSecurityDescriptor, IsValidSid, IsWellKnownSid,
            OWNER_SECURITY_INFORMATION, PSID, SE_DACL_PRESENT, SE_DACL_PROTECTED, TOKEN_QUERY,
            TOKEN_USER, TokenUser, WinAnonymousSid,
        },
        Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, FILE_ALL_ACCESS, FILE_APPEND_DATA,
            FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ,
            FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
            FILE_TRAVERSE, FILE_TYPE_DISK, GetFileInformationByHandle, GetFileType, READ_CONTROL,
            SYNCHRONIZE,
        },
        System::{
            IO::IO_STATUS_BLOCK,
            SystemServices::ACCESS_ALLOWED_ACE_TYPE,
            Threading::{GetCurrentProcess, GetCurrentThread, OpenProcessToken, OpenThreadToken},
        },
    },
};

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}

fn win32(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Owns one LocalAlloc-family allocation returned by a successful SDK call.
struct LocalAllocation(*mut core::ffi::c_void);
impl Drop for LocalAllocation {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this pointer came from an SDK API documented to require
            // LocalFree, is owned solely by this guard, and is freed once.
            unsafe {
                LocalFree(self.0);
            }
        }
    }
}

struct Sid {
    // SID requires DWORD alignment. Preserve it rather than casting Vec<u8>.
    words: Vec<u32>,
    len: usize,
}
impl Sid {
    fn pointer(&self) -> PSID {
        self.words.as_ptr().cast_mut().cast()
    }

    fn text(&self) -> io::Result<String> {
        let mut text = null_mut();
        // SAFETY: self owns a valid, DWORD-aligned SID; the SDK initializes the
        // out-pointer to a LocalFree-compatible, NUL-terminated UTF-16 string.
        win32(unsafe { ConvertSidToStringSidW(self.pointer(), &mut text) })?;
        if text.is_null() {
            return Err(invalid("missing token SID text"));
        }
        let text = LocalAllocation(text.cast());
        // SAFETY: ConvertSidToStringSidW guarantees a NUL-terminated allocation;
        // a Windows SID string fits well within this conservative bound.
        let units = unsafe {
            let pointer = text.0.cast::<u16>();
            let mut len = 0;
            while len < 256 && *pointer.add(len) != 0 {
                len += 1;
            }
            if len == 256 {
                return Err(invalid("invalid token SID text"));
            }
            std::slice::from_raw_parts(pointer, len)
        };
        String::from_utf16(units).map_err(|_| invalid("invalid token SID encoding"))
    }

    fn matches(&self, other: &Self) -> bool {
        self.len == other.len && self.words == other.words
    }
}

fn effective_sid() -> io::Result<Sid> {
    let mut token = null_mut();
    // SAFETY: pseudo-handles are supplied by the SDK, token is a live writable
    // out-pointer, and TOKEN_QUERY grants no mutation capability.
    let thread_result = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut token) };
    if thread_result == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_NO_TOKEN as i32) {
            return Err(error);
        }
        // SAFETY: same out-pointer contract; fallback is only for no thread token.
        win32(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) })?;
    }
    if token.is_null() {
        return Err(invalid("missing effective token handle"));
    }
    // SAFETY: successful OpenThreadToken/OpenProcessToken transfers one valid
    // closeable handle; OwnedHandle closes it once on every following path.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut required = 0;
    // SAFETY: null/zero is the documented size-query pattern; required is writable.
    let query = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            null_mut(),
            0,
            &mut required,
        )
    };
    let error = io::Error::last_os_error();
    if query != 0
        || error.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32)
        || (required as usize) < size_of::<TOKEN_USER>()
        || required > 65_536
    {
        return Err(invalid("cannot query effective token user size"));
    }
    let mut buffer = vec![0usize; (required as usize).div_ceil(size_of::<usize>())];
    let capacity = (buffer.len() * size_of::<usize>()) as u32;
    // SAFETY: usize storage is sufficiently aligned for TOKEN_USER and remains
    // alive; its byte capacity is passed exactly and required is writable.
    win32(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            capacity,
            &mut required,
        )
    })?;
    if required as usize > buffer.len() * size_of::<usize>()
        || (required as usize) < size_of::<TOKEN_USER>()
    {
        return Err(invalid("invalid effective token user size"));
    }
    // SAFETY: successful TokenUser query initializes the aligned TOKEN_USER.
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    let pointer = user.User.Sid;
    let base = buffer.as_ptr() as usize;
    let end = base
        .checked_add(required as usize)
        .ok_or_else(|| invalid("invalid token buffer"))?;
    let start = pointer as usize;
    if start < base || start.checked_add(8).is_none_or(|value| value > end) {
        return Err(invalid("effective SID outside token buffer"));
    }
    // SAFETY: the minimum eight-byte SID header lies inside the token buffer.
    let subauthorities = unsafe { *pointer.cast::<u8>().add(1) } as usize;
    let sid_len = 8 + subauthorities * size_of::<u32>();
    if start.checked_add(sid_len).is_none_or(|value| value > end) {
        return Err(invalid("effective SID exceeds token buffer"));
    }
    // SAFETY: SID bytes are bounded by the initialized token allocation above.
    if unsafe { IsValidSid(pointer) } == 0 {
        return Err(invalid("invalid effective user SID"));
    }
    // SAFETY: the bounded SDK-valid SID is live. Anonymous logon is not an
    // authenticated owner identity, even when Windows allows querying it.
    if unsafe { IsWellKnownSid(pointer, WinAnonymousSid) } != 0 {
        return Err(invalid("anonymous audit identity is not allowed"));
    }
    // SAFETY: SDK-valid SID pointer stays live; GetLengthSid reads that SID.
    if unsafe { GetLengthSid(pointer) } as usize != sid_len {
        return Err(invalid("invalid effective SID length"));
    }
    let mut words = vec![0u32; sid_len.div_ceil(size_of::<u32>())];
    // SAFETY: disjoint source/destination allocations each hold sid_len bytes;
    // destination is DWORD-aligned and stores an owned copy after token drops.
    unsafe {
        std::ptr::copy_nonoverlapping(pointer.cast::<u8>(), words.as_mut_ptr().cast(), sid_len);
    }
    Ok(Sid {
        words,
        len: sid_len,
    })
}

fn descriptor(sddl: &str) -> io::Result<LocalAllocation> {
    let wide = sddl.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let mut descriptor = null_mut();
    // SAFETY: NUL-terminated UTF-16 is alive for this call, and writable output
    // receives a LocalFree-compatible descriptor owned by the returned guard.
    win32(unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        )
    })?;
    if descriptor.is_null() {
        return Err(invalid("missing private security descriptor"));
    }
    Ok(LocalAllocation(descriptor))
}

pub(super) struct PrivateHandles {
    root: File,
    directory: File,
    file: File,
    sid: Sid,
}
impl PrivateHandles {
    pub(super) fn open(root: &Path) -> io::Result<Self> {
        Self::open_mode(root, false, false)
    }
    pub(super) fn open_existing(root: &Path, writable: bool) -> io::Result<Self> {
        Self::open_mode(root, true, writable)
    }
    fn open_mode(root: &Path, existing: bool, writable: bool) -> io::Result<Self> {
        let sid = effective_sid()?;
        let owner = sid.text()?;
        let descriptor = descriptor(&format!("O:{owner}D:P(A;;FA;;;{owner})"))?;
        let root = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE | READ_CONTROL | SYNCHRONIZE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(root)?;
        verify_type(&root, true)?;
        let directory = if existing {
            open_child_mode(
                &root,
                ".anvilyn",
                true,
                &descriptor,
                FILE_OPEN,
                false,
                false,
            )?
        } else {
            open_child(&root, ".anvilyn", true, &descriptor)?
        };
        verify_type(&directory, true)?;
        verify_security(&directory, &sid)?;
        let file = if existing {
            open_child_mode(
                &directory,
                "audit.jsonl",
                false,
                &descriptor,
                FILE_OPEN,
                writable,
                false,
            )?
        } else {
            open_child(&directory, "audit.jsonl", false, &descriptor)?
        };
        let result = Self {
            root,
            directory,
            file,
            sid,
        };
        result.verify()?;
        Ok(result)
    }

    pub(super) fn private_file(&self, name: &str, create: bool) -> io::Result<File> {
        self.verify()?;
        if !archive_name(name) {
            return Err(invalid("invalid snapshot name"));
        }
        let owner = self.sid.text()?;
        let descriptor = descriptor(&format!("O:{owner}D:P(A;;FA;;;{owner})"))?;
        let file = open_child_mode(
            &self.directory,
            name,
            false,
            &descriptor,
            if create { FILE_CREATE } else { FILE_OPEN },
            create,
            false,
        )?;
        self.verify_private(&file)?;
        Ok(file)
    }
    pub(super) fn verify_private(&self, file: &File) -> io::Result<()> {
        self.verify()?;
        verify_type(file, false)?;
        verify_security(file, &self.sid)
    }

    pub(super) fn file(&self) -> &File {
        &self.file
    }

    pub(super) fn verify(&self) -> io::Result<()> {
        if !self.sid.matches(&effective_sid()?) {
            return Err(invalid("audit effective user changed"));
        }
        verify_type(&self.root, true)?;
        verify_type(&self.directory, true)?;
        verify_security(&self.directory, &self.sid)?;
        verify_type(&self.file, false)?;
        verify_security(&self.file, &self.sid)
    }
}

fn open_child(
    parent: &File,
    name: &str,
    directory: bool,
    security: &LocalAllocation,
) -> io::Result<File> {
    open_child_mode(parent, name, directory, security, FILE_CREATE, false, true)
}
fn archive_name(name: &str) -> bool {
    let Some(label) = name.strip_prefix("recovery-").and_then(|s| {
        s.strip_suffix(".receipt.json")
            .or_else(|| s.strip_suffix(".jsonl"))
    }) else {
        return false;
    };
    (1..=32).contains(&label.len())
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn open_child_mode(
    parent: &File,
    name: &str,
    directory: bool,
    security: &LocalAllocation,
    disposition: u32,
    writable: bool,
    append: bool,
) -> io::Result<File> {
    // Only literal single-component names may reach NtCreateFile. In
    // particular do not accept ADS colons, slashes, dot components or NUL.
    if !matches!(name, ".anvilyn" | "audit.jsonl") && !archive_name(name) {
        return Err(invalid("invalid private audit component"));
    }
    let wide = name.encode_utf16().collect::<Vec<_>>();
    let length = u16::try_from(wide.len() * size_of::<u16>())
        .map_err(|_| invalid("audit component too long"))?;
    let unicode = UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: wide.as_ptr().cast_mut(),
    };
    let mut attributes = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: &unicode,
        Attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
        SecurityDescriptor: security.0.cast(),
        SecurityQualityOfService: null(),
    };
    // FILE_GENERIC_READ includes READ_CONTROL, READ_ATTRIBUTES, READ_EA and
    // SYNCHRONIZE, matching LockFileEx's documented GENERIC_READ contract.
    // FILE_APPEND_DATA adds no FILE_WRITE_DATA overwrite permission.
    let access = if directory {
        READ_CONTROL | FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE
    } else {
        FILE_GENERIC_READ
            | if writable {
                FILE_GENERIC_WRITE
            } else if append {
                FILE_APPEND_DATA
            } else {
                0
            }
    };
    let creation_options = FILE_SYNCHRONOUS_IO_NONALERT
        | if directory {
            // The SDK's DIRECTORY option list excludes OPEN_REPARSE_POINT.
            // OBJ_DONT_REPARSE rejects redirects during exclusive creation,
            // including dangling links whose targets do not yet exist.
            FILE_DIRECTORY_FILE
        } else {
            FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT
        };
    let mut handle = null_mut();
    let mut status_block = IO_STATUS_BLOCK::default();
    // SAFETY: parent owns the live root handle; counted UTF-16, attributes,
    // descriptor and outputs remain alive. Disposition is FILE_CREATE or FILE_OPEN,
    // never overwrite/delete-on-close. Existing opens supply no creation descriptor.
    // No handle inheritance is enabled; owner overwrite access is a separate mode.
    if disposition == FILE_OPEN {
        attributes.SecurityDescriptor = null_mut();
        attributes.Attributes = OBJ_CASE_INSENSITIVE;
    }
    let mut status = unsafe {
        NtCreateFile(
            &mut handle,
            access,
            &attributes,
            &mut status_block,
            null(),
            FILE_ATTRIBUTE_NORMAL,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            disposition,
            if disposition == FILE_OPEN && directory {
                FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_REPARSE_POINT
            } else {
                creation_options
            },
            null(),
            0,
        )
    };
    if status == STATUS_OBJECT_NAME_COLLISION && append {
        // Open the final object itself for inspection. Existing objects receive
        // no creation descriptor and no permission repair on this path.
        attributes.Attributes = OBJ_CASE_INSENSITIVE;
        attributes.SecurityDescriptor = null();
        let existing_options = FILE_SYNCHRONOUS_IO_NONALERT
            | FILE_OPEN_REPARSE_POINT
            | if directory {
                0
            } else {
                FILE_NON_DIRECTORY_FILE
            };
        // SAFETY: same live arguments; FILE_OPEN opens the final reparse object
        // itself, never its target. A directory is checked by its resulting
        // handle to avoid the undocumented DIRECTORY|REPARSE combination.
        status = unsafe {
            NtCreateFile(
                &mut handle,
                access,
                &attributes,
                &mut status_block,
                null(),
                FILE_ATTRIBUTE_NORMAL,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                FILE_OPEN,
                existing_options,
                null(),
                0,
            )
        };
    }
    if status != STATUS_SUCCESS {
        // SAFETY: pure SDK status translation, with no borrowed memory.
        return Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(status) } as i32,
        ));
    }
    if handle.is_null() {
        return Err(invalid("missing private audit handle"));
    }
    // SAFETY: successful synchronous NtCreateFile returned sole ownership of
    // one closeable file handle; File closes it exactly once on every path.
    Ok(unsafe { File::from_raw_handle(handle) })
}

fn verify_type(file: &File, directory: bool) -> io::Result<()> {
    // SAFETY: file owns a live handle; no pointers are dereferenced by caller.
    if unsafe { GetFileType(file.as_raw_handle()) } != FILE_TYPE_DISK {
        return Err(invalid("audit object is not a disk object"));
    }
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: live handle and writable SDK-sized metadata output.
    win32(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) })?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0) != directory
        || (!directory && info.nNumberOfLinks != 1)
    {
        return Err(invalid(
            "invalid audit object type, reparse point, or hardlink",
        ));
    }
    Ok(())
}

fn verify_security(file: &File, expected: &Sid) -> io::Result<()> {
    let mut owner = null_mut();
    let mut descriptor = null_mut();
    // SAFETY: file has READ_CONTROL; outputs receive SDK-owned descriptor and
    // borrowed owner pointer into it. The guard keeps both live until return.
    let error = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    };
    if error != 0 {
        return Err(io::Error::from_raw_os_error(error as i32));
    }
    let descriptor = LocalAllocation(descriptor);
    if descriptor.0.is_null() || owner.is_null() {
        return Err(invalid("missing audit security descriptor owner"));
    }
    // SAFETY: SDK returned an allocated security descriptor and contained SID;
    // neither pointer escapes the owning descriptor guard.
    if unsafe { IsValidSecurityDescriptor(descriptor.0) } == 0
        || unsafe { IsValidSid(owner) } == 0
        || unsafe { EqualSid(owner, expected.pointer()) } == 0
    {
        return Err(invalid("audit object owner differs from effective user"));
    }
    let mut control = 0;
    let mut revision = 0;
    // SAFETY: valid descriptor, correctly typed writable control/revision outputs.
    win32(unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) })?;
    if control & (SE_DACL_PRESENT | SE_DACL_PROTECTED) != SE_DACL_PRESENT | SE_DACL_PROTECTED {
        return Err(invalid("audit DACL must be present and protected"));
    }
    verify_acl(&descriptor, expected)
}

/// Inspect an SDK-owned valid descriptor, retaining its allocation throughout.
fn verify_acl(descriptor: &LocalAllocation, expected: &Sid) -> io::Result<()> {
    let mut present = 0;
    let mut defaulted = 0;
    let mut acl = null_mut();
    // SAFETY: descriptor is valid and live; ACL remains owned by its guard.
    win32(unsafe {
        GetSecurityDescriptorDacl(descriptor.0, &mut present, &mut acl, &mut defaulted)
    })?;
    if present == 0 || acl.is_null() {
        return Err(invalid("missing audit DACL"));
    }
    // SAFETY: SDK-returned ACL resides in the live descriptor allocation.
    if unsafe { IsValidAcl(acl) } == 0 {
        return Err(invalid("invalid audit DACL"));
    }
    // SAFETY: validated ACL contains a readable ACL header.
    let acl_header: ACL = unsafe { acl.read_unaligned() };
    if acl_header.AceCount != 1 {
        return Err(invalid("audit DACL must allow only its owner"));
    }
    let mut ace = null_mut();
    // SAFETY: validated ACL has exactly one ACE and output is writable.
    win32(unsafe { GetAce(acl, 0, &mut ace) })?;
    if ace.is_null() {
        return Err(invalid("missing audit ACE"));
    }
    // SAFETY: IsValidAcl/GetAce guarantee a readable ACE_HEADER within the ACL.
    let header: ACE_HEADER = unsafe { ace.cast::<ACE_HEADER>().read_unaligned() };
    let acl_start = acl as usize;
    let acl_end = acl_start
        .checked_add(acl_header.AclSize as usize)
        .ok_or_else(|| invalid("invalid ACL size"))?;
    let ace_start = ace as usize;
    let ace_len = header.AceSize as usize;
    let sid_offset = offset_of!(ACCESS_ALLOWED_ACE, SidStart);
    if header.AceType as u32 != ACCESS_ALLOWED_ACE_TYPE
        || header.AceFlags != 0
        || ace_start < acl_start + size_of::<ACL>()
        || ace_len < sid_offset + 8
        || ace_start
            .checked_add(ace_len)
            .is_none_or(|value| value > acl_end)
    {
        return Err(invalid("unexpected audit ACE type, flags, or size"));
    }
    // SAFETY: checked ACE bounds include the mask and minimum SID header.
    let mask = unsafe {
        ace.cast::<u8>()
            .add(offset_of!(ACCESS_ALLOWED_ACE, Mask))
            .cast::<u32>()
            .read_unaligned()
    };
    // SAFETY: sid_offset + eight SID header bytes fit the checked ACE.
    let sid = unsafe { ace.cast::<u8>().add(sid_offset) };
    // SAFETY: SID subauthority count lies inside the validated ACE bounds.
    let sid_len = 8 + unsafe { *sid.add(1) } as usize * size_of::<u32>();
    if mask != FILE_ALL_ACCESS || sid_offset + sid_len != ace_len {
        return Err(invalid(
            "audit ACE access or SID length differs from policy",
        ));
    }
    // SAFETY: full SID bytes were bounded above and descriptor is still live.
    if unsafe { IsValidSid(sid.cast()) } == 0
        || unsafe { EqualSid(sid.cast(), expected.pointer()) } == 0
    {
        return Err(invalid("audit ACE must grant only its owner"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
