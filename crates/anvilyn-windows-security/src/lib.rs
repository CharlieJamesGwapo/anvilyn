//! Private Windows audit objects, created with a protected owner-only DACL.
//!
//! The safe interface retains the root, directory and file handles without
//! delete sharing. Call `verify` under the storage operation lock before I/O.
//! The isolated FFI module is the only exception to this crate's unsafe deny;
//! application crates continue to forbid unsafe code.
//!
//! This protects against other ordinary Windows users. A malicious process
//! running as the same SID, an administrator, or SYSTEM can change security
//! between a check and I/O; Windows provides no atomic ACL-check-and-I/O call.
#![cfg(windows)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

#[allow(unsafe_code)]
mod ffi;

use std::{fs::File, io, path::Path};

/// Retained handles and the effective user identity for a private audit log.
pub struct PrivateAudit {
    inner: ffi::PrivateHandles,
}

impl PrivateAudit {
    /// Open or exclusively create private audit objects without repairing any
    /// existing object's permissions or reading its data.
    pub fn open(root: &Path) -> io::Result<Self> {
        Ok(Self {
            inner: ffi::PrivateHandles::open(root)?,
        })
    }

    /// The same retained append-only file handle validated by `verify`.
    pub fn file(&self) -> &File {
        self.inner.file()
    }

    /// Recheck effective identity, type, reparse/link status, owner and DACL.
    pub fn verify(&self) -> io::Result<()> {
        self.inner.verify()
    }
}
