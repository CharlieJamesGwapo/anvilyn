use super::*;
use fs2::FileExt;
use std::io::{Read, Seek, SeekFrom, Write};
use windows_sys::Win32::{
    Foundation::{
        ERROR_CANT_OPEN_ANONYMOUS, ERROR_INVALID_OWNER, ERROR_PRIVILEGE_NOT_HELD, GENERIC_WRITE,
    },
    Security::{
        Authorization::{ConvertSecurityDescriptorToStringSecurityDescriptorW, SetSecurityInfo},
        GetSecurityDescriptorOwner, ImpersonateAnonymousToken, PROTECTED_DACL_SECURITY_INFORMATION,
        RevertToSelf, UNPROTECTED_DACL_SECURITY_INFORMATION,
    },
    Storage::FileSystem::{WRITE_DAC, WRITE_OWNER},
    System::{
        IO::DeviceIoControl, Ioctl::FSCTL_SET_REPARSE_POINT,
        SystemServices::IO_REPARSE_TAG_MOUNT_POINT,
    },
};

const SENTINEL: &[u8] = b"{\"unchanged\":true}\n";

fn set_path_security(path: &Path, sddl: &str, owner: bool) -> io::Result<()> {
    let file = OpenOptions::new()
        .access_mode(READ_CONTROL | WRITE_DAC | if owner { WRITE_OWNER } else { 0 })
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    set_handle_security(&file, sddl, owner)
}

fn set_handle_security(file: &File, sddl: &str, owner: bool) -> io::Result<()> {
    let descriptor = descriptor(sddl)?;
    let mut present = 0;
    let mut defaulted = 0;
    let mut acl = null_mut();
    let mut control = 0;
    let mut revision = 0;
    let mut sid = null_mut();
    // SAFETY: all outputs are local and correctly typed; descriptor guard owns
    // its valid SDK descriptor and all returned pointers for this whole call.
    unsafe {
        win32(GetSecurityDescriptorDacl(
            descriptor.0,
            &mut present,
            &mut acl,
            &mut defaulted,
        ))?;
        win32(GetSecurityDescriptorControl(
            descriptor.0,
            &mut control,
            &mut revision,
        ))?;
        if owner {
            win32(GetSecurityDescriptorOwner(
                descriptor.0,
                &mut sid,
                &mut defaulted,
            ))?;
        }
    }
    let information = DACL_SECURITY_INFORMATION
        | if control & SE_DACL_PROTECTED != 0 {
            PROTECTED_DACL_SECURITY_INFORMATION
        } else {
            UNPROTECTED_DACL_SECURITY_INFORMATION
        }
        | if owner { OWNER_SECURITY_INFORMATION } else { 0 };
    // SAFETY: handle is live with requested mutation rights, descriptor-backed
    // owner/ACL pointers stay live, and this mutator is test-fixture-only.
    let result = unsafe {
        SetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            information,
            sid,
            null_mut(),
            acl,
            null(),
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

fn security_snapshot(path: &Path) -> io::Result<Vec<u16>> {
    let file = OpenOptions::new()
        .access_mode(READ_CONTROL)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    handle_security_snapshot(&file)
}

fn handle_security_snapshot(file: &File) -> io::Result<Vec<u16>> {
    let mut security = null_mut();
    // SAFETY: live READ_CONTROL handle and writable SDK output pointer.
    let result = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut security,
        )
    };
    if result != 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }
    let security = LocalAllocation(security);
    let mut text = null_mut();
    let mut len = 0;
    // SAFETY: valid live descriptor and writable string/length outputs; returned
    // text is LocalFree-compatible and len counts its UTF-16 allocation.
    win32(unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            security.0,
            SDDL_REVISION_1,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut text,
            &mut len,
        )
    })?;
    let text = LocalAllocation(text.cast());
    if text.0.is_null() {
        return Err(invalid("missing security snapshot"));
    }
    // SAFETY: SDK returned len UTF-16 units in the allocation retained by guard.
    Ok(unsafe { std::slice::from_raw_parts(text.0.cast::<u16>(), len as usize) }.to_vec())
}

fn read_retained(file: &File) -> Vec<u8> {
    let mut file = file;
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn creates_protected_children_under_inheritable_everyone_parent() {
    let root = tempfile::tempdir().unwrap();
    set_path_security(root.path(), "D:P(A;OICI;FA;;;WD)", false).unwrap();
    let audit = PrivateHandles::open(root.path()).unwrap();
    audit.verify().unwrap();
    FileExt::try_lock_exclusive(audit.file()).unwrap();
    let mut file = audit.file();
    file.write_all(SENTINEL).unwrap();
    file.sync_data().unwrap();
    FileExt::unlock(audit.file()).unwrap();
    FileExt::try_lock_shared(audit.file()).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    FileExt::unlock(audit.file()).unwrap();
    assert_eq!(bytes, SENTINEL);
    // Even an explicit seek cannot turn this handle into an overwrite handle.
    file.seek(SeekFrom::Start(0)).unwrap();
    file.write_all(SENTINEL).unwrap();
    assert_eq!(read_retained(audit.file()), [SENTINEL, SENTINEL].concat());
    PrivateHandles::open(root.path()).unwrap().verify().unwrap();
}

#[test]
fn existing_bad_directory_and_file_acls_are_rejected_unchanged() {
    let sid = effective_sid().unwrap();
    let owner = sid.text().unwrap();
    for directory in [true, false] {
        for acl in [
            "D:P(A;;FA;;;WD)".to_owned(),
            "D:NO_ACCESS_CONTROL".to_owned(),
            "D:P".to_owned(),
            "D:(A;ID;FA;;;WD)".to_owned(),
            format!("D:(A;;FA;;;{owner})"),
            format!("D:P(A;;FA;;;{owner})(A;;GR;;;WD)"),
            format!("D:P(A;;FA;;;{owner})(A;;FA;;;SY)"),
            format!("D:P(D;;GR;;;WD)(A;;FA;;;{owner})"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let audit = PrivateHandles::open(root.path()).unwrap();
            let mut file = audit.file();
            file.write_all(SENTINEL).unwrap();
            let path = root.path().join(if directory {
                ".anvilyn"
            } else {
                ".anvilyn/audit.jsonl"
            });
            // Retain inspection/restore rights before denying new opens. A
            // restrictive fixture must not depend on reopening itself later.
            let control = OpenOptions::new()
                .access_mode(READ_CONTROL | WRITE_DAC)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&path)
                .unwrap();
            set_handle_security(&control, &acl, false).unwrap();
            let before = handle_security_snapshot(&control).unwrap();
            assert!(PrivateHandles::open(root.path()).is_err(), "{acl}");
            assert_eq!(handle_security_snapshot(&control).unwrap(), before, "{acl}");
            assert_eq!(read_retained(audit.file()), SENTINEL);
            // Restore only this generated fixture after preservation assertions,
            // so the temporary directory can be cleaned up normally.
            set_handle_security(&control, &format!("D:P(A;;FA;;;{owner})"), false).unwrap();
        }
    }
}

#[test]
fn existing_wrong_owner_is_rejected_when_windows_permits_fixture() {
    let sid = effective_sid().unwrap().text().unwrap();
    for directory in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let audit = PrivateHandles::open(root.path()).unwrap();
        let mut file = audit.file();
        file.write_all(SENTINEL).unwrap();
        let path = root.path().join(if directory {
            ".anvilyn"
        } else {
            ".anvilyn/audit.jsonl"
        });
        match set_path_security(&path, &format!("O:BAD:P(A;;FA;;;{sid})"), true) {
            Ok(()) => {
                let before = security_snapshot(&path).unwrap();
                assert!(PrivateHandles::open(root.path()).is_err());
                assert!(audit.verify().is_err());
                assert_eq!(security_snapshot(&path).unwrap(), before);
                assert_eq!(read_retained(audit.file()), SENTINEL);
            }
            Err(error)
                if matches!(error.raw_os_error(), Some(code)
                if code == ERROR_INVALID_OWNER as i32 || code == ERROR_PRIVILEGE_NOT_HELD as i32) =>
            {
                panic!(
                    "UNAVAILABLE: wrong-owner enforcement was not exercised; Windows denied BUILTIN\\Administrators owner assignment: {error}"
                );
            }
            Err(error) => panic!("unexpected wrong-owner fixture failure: {error}"),
        }
    }
}

#[test]
fn post_open_directory_or_file_acl_tampering_blocks_verify() {
    for directory in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let audit = PrivateHandles::open(root.path()).unwrap();
        let mut file = audit.file();
        file.write_all(SENTINEL).unwrap();
        let path = root.path().join(if directory {
            ".anvilyn"
        } else {
            ".anvilyn/audit.jsonl"
        });
        set_path_security(&path, "D:P(A;;FA;;;WD)", false).unwrap();
        assert!(audit.verify().is_err());
        assert_eq!(
            std::fs::read(root.path().join(".anvilyn/audit.jsonl")).unwrap(),
            SENTINEL
        );
    }
}

#[test]
fn hardlinks_before_and_after_open_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let audit = PrivateHandles::open(root.path()).unwrap();
    let path = root.path().join(".anvilyn/audit.jsonl");
    std::fs::hard_link(&path, root.path().join("extra-link")).unwrap();
    assert!(audit.verify().is_err());
    assert!(PrivateHandles::open(root.path()).is_err());
}

#[test]
fn retained_handles_pin_directory_file_and_root_names() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("root");
    std::fs::create_dir(&root).unwrap();
    let audit = PrivateHandles::open(&root).unwrap();
    assert!(std::fs::rename(root.join(".anvilyn/audit.jsonl"), root.join("moved-file")).is_err());
    assert!(std::fs::rename(root.join(".anvilyn"), root.join("moved-dir")).is_err());
    assert!(std::fs::rename(&root, parent.path().join("moved-root")).is_err());
    audit.verify().unwrap();
}

#[test]
fn directory_and_file_symlinks_are_rejected_without_target_changes() {
    use std::os::windows::fs::{symlink_dir, symlink_file};
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("secret");
    std::fs::write(&secret, SENTINEL).unwrap();
    match symlink_dir(outside.path(), root.path().join(".anvilyn")) {
        Ok(()) => assert!(PrivateHandles::open(root.path()).is_err()),
        Err(e) if e.raw_os_error() == Some(ERROR_PRIVILEGE_NOT_HELD as i32) => {
            panic!(
                "UNAVAILABLE: directory symlink enforcement was not exercised; Windows denied symlink privilege: {e}"
            );
        }
        Err(e) => panic!("unexpected directory symlink failure: {e}"),
    }
    let root = tempfile::tempdir().unwrap();
    let audit = PrivateHandles::open(root.path()).unwrap();
    drop(audit);
    // Keep the original file: rename it before installing a symlink fixture.
    std::fs::rename(
        root.path().join(".anvilyn/audit.jsonl"),
        root.path().join("saved-audit"),
    )
    .unwrap();
    match symlink_file(&secret, root.path().join(".anvilyn/audit.jsonl")) {
        Ok(()) => assert!(PrivateHandles::open(root.path()).is_err()),
        Err(e) if e.raw_os_error() == Some(ERROR_PRIVILEGE_NOT_HELD as i32) => {
            panic!(
                "UNAVAILABLE: file symlink enforcement was not exercised; Windows denied symlink privilege: {e}"
            );
        }
        Err(e) => panic!("unexpected file symlink failure: {e}"),
    }
    assert_eq!(std::fs::read(secret).unwrap(), SENTINEL);
}

#[test]
fn dangling_directory_symlink_cannot_create_an_outside_target() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let missing = outside.path().join("must-not-be-created");
    match std::os::windows::fs::symlink_dir(&missing, root.path().join(".anvilyn")) {
        Ok(()) => {}
        Err(error) if error.raw_os_error() == Some(ERROR_PRIVILEGE_NOT_HELD as i32) => panic!(
            "UNAVAILABLE: dangling symlink fixture requires Windows symlink privilege: {error}"
        ),
        Err(error) => panic!("unexpected dangling symlink fixture failure: {error}"),
    }
    assert!(PrivateHandles::open(root.path()).is_err());
    assert!(
        !missing.exists(),
        "exclusive creation must never follow a dangling audit redirect"
    );
}

fn make_junction(path: &Path, target: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    std::fs::create_dir(path)?;
    let absolute = std::fs::canonicalize(target)?;
    let target_text = absolute
        .to_str()
        .ok_or_else(|| invalid("junction fixture path encoding"))?;
    let substitute = format!(
        "\\??\\{}",
        target_text.strip_prefix("\\\\?\\").unwrap_or(target_text)
    );
    let substitute = substitute.encode_utf16().collect::<Vec<_>>();
    let print = absolute.as_os_str().encode_wide().collect::<Vec<_>>();
    let mut buffer = Vec::<u8>::new();
    // REPARSE_DATA_BUFFER mount-point layout: tag, length, reserved, four
    // relative UTF-16 byte offsets/lengths, then two terminated names.
    buffer.extend_from_slice(&IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes());
    let path_bytes = (substitute.len() + print.len() + 2) * 2;
    buffer.extend_from_slice(&u16::try_from(8 + path_bytes).unwrap().to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&u16::try_from(substitute.len() * 2).unwrap().to_le_bytes());
    buffer.extend_from_slice(
        &u16::try_from((substitute.len() + 1) * 2)
            .unwrap()
            .to_le_bytes(),
    );
    buffer.extend_from_slice(&u16::try_from(print.len() * 2).unwrap().to_le_bytes());
    for unit in substitute
        .iter()
        .chain(std::iter::once(&0))
        .chain(print.iter())
        .chain(std::iter::once(&0))
    {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }
    let mut aligned = vec![0u32; buffer.len().div_ceil(size_of::<u32>())];
    // SAFETY: separate allocations each cover buffer.len() initialized bytes;
    // the destination's DWORD alignment matches REPARSE_DATA_BUFFER.
    unsafe {
        std::ptr::copy_nonoverlapping(buffer.as_ptr(), aligned.as_mut_ptr().cast(), buffer.len());
    }
    let file = OpenOptions::new()
        .access_mode(GENERIC_WRITE)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let mut returned = 0;
    // SAFETY: SDK handle owns this empty fixture directory, input buffer has
    // validated length/layout and lives through synchronous DeviceIoControl.
    win32(unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_SET_REPARSE_POINT,
            aligned.as_ptr().cast(),
            buffer.len() as u32,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
        )
    })
}

#[test]
fn directory_junction_is_rejected_without_target_reads_or_changes() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("audit.jsonl");
    std::fs::write(&secret, SENTINEL).unwrap();
    make_junction(&root.path().join(".anvilyn"), outside.path()).unwrap();
    assert!(PrivateHandles::open(root.path()).is_err());
    assert_eq!(std::fs::read(secret).unwrap(), SENTINEL);
}

#[test]
fn invalid_roots_fail_without_creating_audit_objects() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");
    assert!(PrivateHandles::open(&missing).is_err());
    assert!(!missing.exists());
    let file = root.path().join("regular-file");
    std::fs::write(&file, SENTINEL).unwrap();
    assert!(PrivateHandles::open(&file).is_err());
    assert_eq!(std::fs::read(file).unwrap(), SENTINEL);
}

#[test]
fn anonymous_thread_never_uses_process_identity_or_accesses_existing_store() {
    let root = tempfile::tempdir().unwrap();
    let audit = PrivateHandles::open(root.path()).unwrap();
    struct Revert;
    impl Drop for Revert {
        fn drop(&mut self) {
            // SAFETY: this guard exists only after successful impersonation on
            // this same test thread; revert before handing it back to libtest.
            assert_ne!(
                unsafe { RevertToSelf() },
                0,
                "cannot restore test thread identity"
            );
        }
    }
    // SAFETY: the SDK pseudo-handle identifies only this test thread; the guard
    // restores its original process identity on normal and unwinding paths.
    win32(unsafe { ImpersonateAnonymousToken(GetCurrentThread()) }).unwrap();
    let guard = Revert;
    // Anonymous logon tokens can be queryable on Windows, but they are not
    // authenticated owner identities and must never select the process user.
    let error = effective_sid()
        .err()
        .expect("anonymous audit identity must be rejected");
    assert!(
        error.raw_os_error() == Some(ERROR_CANT_OPEN_ANONYMOUS as i32)
            || error.kind() == io::ErrorKind::PermissionDenied
    );
    assert!(audit.verify().is_err());
    assert!(PrivateHandles::open(root.path()).is_err());
    drop(guard);
    audit.verify().unwrap();
}

#[test]
fn invalid_security_descriptor_api_error_is_not_success() {
    let error = descriptor("D:invalid")
        .err()
        .expect("invalid SDDL must fail");
    assert!(error.raw_os_error().is_some());
    let root = tempfile::tempdir().unwrap();
    assert!(PrivateHandles::open(root.path()).is_ok());
}

#[test]
fn sdk_ace_flags_are_rejected_and_actual_kernel_normalization_is_observed() {
    let sid = effective_sid().unwrap();
    let owner = sid.text().unwrap();
    for flags in ["ID", "CI", "OI", "NP", "IO"] {
        let sddl = format!("D:P(A;{flags};FA;;;{owner})");
        let original = descriptor(&sddl).unwrap();
        // Every nonzero flag is rejected by the production parser of an actual
        // SDK descriptor. SetSecurityInfo may subsequently normalize flags on
        // filesystem objects; requested SDDL is not proof of stored ACL state.
        assert!(verify_acl(&original, &sid).is_err(), "{flags}");
        for directory in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let audit = PrivateHandles::open(root.path()).unwrap();
            let path = root.path().join(if directory {
                ".anvilyn"
            } else {
                ".anvilyn/audit.jsonl"
            });
            let control = OpenOptions::new()
                .access_mode(READ_CONTROL | WRITE_DAC)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&path)
                .unwrap();
            set_handle_security(&control, &sddl, false).unwrap();
            let before = handle_security_snapshot(&control).unwrap();
            let actual = String::from_utf16(&before).unwrap();
            // SDDL here is independently obtained from GetSecurityInfo plus
            // ConvertSecurityDescriptorToStringSecurityDescriptorW, not the
            // input string or the production validator's result.
            let stored_flags = actual
                .split("(A;")
                .nth(1)
                .and_then(|ace| ace.split(';').next());
            // Inapplicable inherit-only ACEs can be removed entirely. An empty
            // or otherwise unexpected DACL must be rejected, never mistaken
            // for a normalized private allow entry.
            if stored_flags == Some("") {
                verify_security(&control, &sid).unwrap();
                assert!(
                    PrivateHandles::open(root.path()).is_ok(),
                    "normalized {flags}, directory={directory}: {actual}"
                );
            } else {
                assert!(
                    PrivateHandles::open(root.path()).is_err(),
                    "stored flags must be denied: {actual}"
                );
            }
            assert_eq!(handle_security_snapshot(&control).unwrap(), before);
            set_handle_security(&control, &format!("D:P(A;;FA;;;{owner})"), false).unwrap();
            drop(audit);
        }
    }
}

#[test]
fn maintenance_existing_modes_do_not_create_and_runtime_stays_append_only() {
    let root = tempfile::tempdir().unwrap();
    assert!(PrivateHandles::open_existing(root.path(), false).is_err());
    assert!(PrivateHandles::open_existing(root.path(), true).is_err());
    assert!(!root.path().join(".anvilyn").exists());
    let runtime = PrivateHandles::open(root.path()).unwrap();
    assert!(runtime.file().set_len(0).is_err());
    let read = PrivateHandles::open_existing(root.path(), false).unwrap();
    assert!(
        read.file()
            .try_clone()
            .unwrap()
            .write_all(b"forbidden")
            .is_err()
    );
    assert!(read.file().set_len(0).is_err());
    let owner = PrivateHandles::open_existing(root.path(), true).unwrap();
    owner.file().set_len(0).unwrap();
    owner.verify().unwrap();
}
#[test]
fn private_snapshots_are_create_only_protected_and_existing_reads_have_no_write_access() {
    let root = tempfile::tempdir().unwrap();
    let owner = PrivateHandles::open(root.path()).unwrap();
    for name in ["recovery-test.jsonl", "recovery-test.receipt.json"] {
        let mut file = owner.private_file(name, true).unwrap();
        file.write_all(b"private").unwrap();
        file.sync_all().unwrap();
        owner.verify_private(&file).unwrap();
        assert!(owner.private_file(name, true).is_err());
        let mut read = owner.private_file(name, false).unwrap();
        assert!(read.write_all(b"forbidden").is_err());
        assert!(read.set_len(0).is_err());
        let mut bytes = Vec::new();
        read.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"private");
    }
    for name in [
        "../bad",
        "recovery-x:y.jsonl",
        "audit.jsonl",
        "recovery-Upper.jsonl",
    ] {
        assert!(owner.private_file(name, true).is_err());
    }
}
#[test]
fn retained_snapshot_revalidation_rejects_acl_tampering() {
    let root = tempfile::tempdir().unwrap();
    let owner = PrivateHandles::open(root.path()).unwrap();
    let file = owner.private_file("recovery-tamper.jsonl", true).unwrap();
    let sid = effective_sid().unwrap().text().unwrap();
    set_path_security(
        &root.path().join(".anvilyn/recovery-tamper.jsonl"),
        &format!("D:P(A;;FA;;;{sid})(A;;FR;;;WD)"),
        false,
    )
    .unwrap();
    assert!(owner.verify_private(&file).is_err());
    assert!(owner.private_file("recovery-tamper.jsonl", false).is_err());
}
