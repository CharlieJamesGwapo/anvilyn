//! Explicit owner maintenance; normal Store remains append-only. Never deletes evidence.
use crate::{MAX_LOG_BYTES, MAX_RECORD_BYTES, acquire_lock};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

pub const MAX_EVIDENCE_SOURCES: usize = 16;
pub const MAX_EVIDENCE_BYTES: u64 = 32 * 1024 * 1024;

pub struct Snapshot {
    pub bytes: Vec<u8>,
    pub sha256: String,
}
#[derive(Debug, Serialize)]
pub struct RecoveryReceipt {
    pub schema_version: u32,
    pub archive: String,
    pub original_sha256: String,
    pub original_bytes: u64,
    pub intent: String,
}
impl<'de> Deserialize<'de> for RecoveryReceipt {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            schema_version: u32,
            archive: String,
            original_sha256: String,
            original_bytes: u64,
            intent: String,
        }
        struct Object;
        impl<'de> serde::de::Visitor<'de> for Object {
            type Value = RecoveryReceipt;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a recovery intent object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> Result<Self::Value, A::Error> {
                let f = Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(RecoveryReceipt {
                    schema_version: f.schema_version,
                    archive: f.archive,
                    original_sha256: f.original_sha256,
                    original_bytes: f.original_bytes,
                    intent: f.intent,
                })
            }
        }
        d.deserialize_map(Object)
    }
}
pub struct OwnerStore {
    private: PrivateFiles,
    file: File,
    writable: bool,
}
fn denied() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "private audit maintenance refused",
    )
}
fn label_ok(s: &str) -> bool {
    (1..=32).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn hash_ok(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn read(file: &mut File, maximum: u64) -> io::Result<Vec<u8>> {
    if file.metadata()?.len() > maximum {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "audit exceeds inspection bound",
        ));
    }
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    file.take(maximum + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > maximum {
        return Err(denied());
    }
    Ok(bytes)
}
impl OwnerStore {
    /// Pure validation, before selecting write-capable existing-file access.
    pub fn validate_request(label: &str, expected: &str) -> io::Result<()> {
        Self::validate_label(label)?;
        if !hash_ok(expected) {
            return Err(denied());
        }
        Ok(())
    }
    pub fn validate_label(label: &str) -> io::Result<()> {
        if !label_ok(label) {
            return Err(denied());
        }
        Ok(())
    }
    pub fn open(root: &Path, writable: bool) -> io::Result<Self> {
        let (private, file) = PrivateFiles::open(root, writable)?;
        Ok(Self {
            private,
            file,
            writable,
        })
    }
    pub fn snapshot(&mut self) -> io::Result<Snapshot> {
        acquire_lock(&self.file, false)?;
        let result = self.snapshot_locked();
        finish(result, FileExt::unlock(&self.file))
    }
    fn snapshot_locked(&mut self) -> io::Result<Snapshot> {
        self.private.verify_active(&self.file)?;
        let bytes = read(&mut self.file, MAX_LOG_BYTES)?;
        self.private.verify_active(&self.file)?;
        Ok(Snapshot {
            sha256: digest(&bytes),
            bytes,
        })
    }
    /// Pure selection validation; no discovery, file creation or writable access.
    pub fn validate_selection(active: bool, labels: &[String]) -> io::Result<()> {
        let count = labels
            .len()
            .checked_add(usize::from(active))
            .ok_or_else(denied)?;
        if !(1..=MAX_EVIDENCE_SOURCES).contains(&count) {
            return Err(denied());
        }
        for (i, label) in labels.iter().enumerate() {
            Self::validate_label(label)?;
            if labels[..i].contains(label) {
                return Err(denied());
            }
        }
        Ok(())
    }
    /// All-or-error bounded set, active first, under one cooperative shared lock.
    /// Existing active storage remains the lock/security anchor for archive-only reads.
    pub fn selected(&mut self, active: bool, labels: &[String]) -> io::Result<Vec<Snapshot>> {
        Self::validate_selection(active, labels)?;
        acquire_lock(&self.file, false)?;
        let result = (|| {
            self.private.verify_active(&self.file)?;
            let mut remaining = MAX_EVIDENCE_BYTES;
            let mut selected = Vec::new();
            if active {
                let snapshot = self.snapshot_locked()?;
                remaining -= snapshot.bytes.len() as u64;
                selected.push(snapshot);
            }
            for label in labels {
                let snapshot = self.archived_locked(label, remaining.min(MAX_LOG_BYTES))?;
                remaining -= snapshot.bytes.len() as u64;
                selected.push(snapshot);
            }
            self.private.verify_active(&self.file)?;
            Ok(selected)
        })();
        finish(result, FileExt::unlock(&self.file))
    }
    pub fn recover(
        &mut self,
        label: &str,
        expected: &str,
        record: &[u8],
    ) -> io::Result<RecoveryReceipt> {
        self.recover_with(label, expected, record, |_| Ok(()))
    }
    fn recover_with(
        &mut self,
        label: &str,
        expected: &str,
        record: &[u8],
        mut checkpoint: impl FnMut(&str) -> io::Result<()>,
    ) -> io::Result<RecoveryReceipt> {
        Self::validate_request(label, expected)?;
        if !self.writable
            || record.is_empty()
            || record.len() > MAX_RECORD_BYTES
            || record.last() != Some(&b'\n')
        {
            return Err(denied());
        }
        serde_json::from_slice::<serde_json::Value>(record).map_err(|_| denied())?;
        acquire_lock(&self.file, true)?;
        let result = (|| {
            self.private.verify_active(&self.file)?;
            let bytes = read(&mut self.file, MAX_LOG_BYTES)?;
            if digest(&bytes) != expected {
                return Err(denied());
            }
            let archive = format!("recovery-{label}.jsonl");
            let intent_name = format!("recovery-{label}.receipt.json");
            let mut backup = self.private.create(&archive)?;
            checkpoint("snapshot_created")?;
            backup.write_all(&bytes)?;
            backup.sync_all()?;
            self.private.verify_named(&backup, &archive)?;
            if read(&mut backup, MAX_LOG_BYTES)? != bytes {
                return Err(denied());
            }
            checkpoint("snapshot_verified")?;
            let receipt = RecoveryReceipt {
                schema_version: 1,
                archive: archive.clone(),
                original_sha256: expected.into(),
                original_bytes: bytes.len() as u64,
                intent: "verified_snapshot_before_active_reset; completion_not_attested".into(),
            };
            let mut intent = self.private.create(&intent_name)?;
            serde_json::to_writer(&mut intent, &receipt)?;
            intent.write_all(b"\n")?;
            intent.sync_all()?;
            self.private.verify_named(&intent, &intent_name)?;
            self.private.sync_directory()?;
            checkpoint("intent_synced")?;
            checkpoint("before_reset")?;
            self.private.verify_active(&self.file)?;
            self.private.verify_named(&backup, &archive)?;
            self.private.verify_named(&intent, &intent_name)?;
            if read(&mut backup, MAX_LOG_BYTES)? != bytes {
                return Err(denied());
            }
            let confirmed: RecoveryReceipt =
                serde_json::from_slice(&read(&mut intent, 4096)?).map_err(|_| denied())?;
            if serde_json::to_vec(&confirmed)? != serde_json::to_vec(&receipt)? {
                return Err(denied());
            }
            if read(&mut self.file, MAX_LOG_BYTES)? != bytes {
                return Err(denied());
            }
            self.file.set_len(0)?;
            self.file.seek(SeekFrom::Start(0))?;
            checkpoint("after_reset")?;
            self.file.write_all(record)?;
            checkpoint("record_written")?;
            self.file.sync_all()?;
            self.private.verify_active(&self.file)?;
            Ok(receipt)
        })();
        finish(result, FileExt::unlock(&self.file))
    }
    pub fn archived(&mut self, label: &str) -> io::Result<Snapshot> {
        if !label_ok(label) {
            return Err(denied());
        }
        acquire_lock(&self.file, false)?;
        let result = self.archived_locked(label, MAX_LOG_BYTES);
        finish(result, FileExt::unlock(&self.file))
    }
    fn archived_locked(&mut self, label: &str, maximum: u64) -> io::Result<Snapshot> {
        self.private.verify_active(&self.file)?;
        let name = format!("recovery-{label}.jsonl");
        let receipt_name = format!("recovery-{label}.receipt.json");
        let mut file = self.private.existing(&name)?;
        let mut intent = self.private.existing(&receipt_name)?;
        let receipt: RecoveryReceipt =
            serde_json::from_slice(&read(&mut intent, 4096)?).map_err(|_| denied())?;
        let bytes = read(&mut file, maximum)?;
        let hash = digest(&bytes);
        if receipt.schema_version != 1
            || receipt.archive != name
            || receipt.original_sha256 != hash
            || receipt.original_bytes != bytes.len() as u64
            || receipt.intent != "verified_snapshot_before_active_reset; completion_not_attested"
        {
            return Err(denied());
        }
        self.private.verify_named(&file, &name)?;
        self.private.verify_named(&intent, &receipt_name)?;
        Ok(Snapshot {
            bytes,
            sha256: hash,
        })
    }
}
fn finish<T>(result: io::Result<T>, unlock: io::Result<()>) -> io::Result<T> {
    match (result, unlock) {
        (Ok(v), Ok(())) => Ok(v),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}

#[cfg(windows)]
struct PrivateFiles {
    security: anvilyn_windows_security::PrivateAudit,
}
#[cfg(windows)]
impl PrivateFiles {
    fn open(root: &Path, writable: bool) -> io::Result<(Self, File)> {
        let security = anvilyn_windows_security::PrivateAudit::open_existing(root, writable)?;
        let file = security.file().try_clone()?;
        Ok((Self { security }, file))
    }
    fn verify_active(&self, _file: &File) -> io::Result<()> {
        self.security.verify()
    }
    fn verify_named(&self, file: &File, _name: &str) -> io::Result<()> {
        self.security.verify_private(file)
    }
    fn create(&self, name: &str) -> io::Result<File> {
        self.security.private_file(name, true)
    }
    fn existing(&self, name: &str) -> io::Result<File> {
        self.security.private_file(name, false)
    }
    // Windows directory metadata durability is filesystem dependent; only file flushes are asserted.
    fn sync_directory(&self) -> io::Result<()> {
        Ok(())
    }
}
#[cfg(unix)]
struct PrivateFiles {
    root: cap_std::fs::Dir,
    dir: cap_std::fs::Dir,
}
#[cfg(unix)]
impl PrivateFiles {
    fn open(root: &Path, writable: bool) -> io::Result<(Self, File)> {
        use cap_fs_ext::DirExt;
        if root.canonicalize()? != root {
            return Err(denied());
        }
        let mut directory = cap_std::fs::Dir::open_ambient_dir("/", cap_std::ambient_authority())?;
        for part in root.components() {
            match part {
                std::path::Component::RootDir => {}
                std::path::Component::Normal(s) => directory = directory.open_dir_nofollow(s)?,
                _ => return Err(denied()),
            }
        }
        let dir = directory.open_dir_nofollow(".anvilyn")?;
        let private = Self {
            root: directory,
            dir,
        };
        let file = private.open_file("audit.jsonl", writable, false)?;
        private.verify_active(&file)?;
        Ok((private, file))
    }
    fn open_file(&self, name: &str, write: bool, create: bool) -> io::Result<File> {
        use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
        use cap_std::fs::OpenOptionsExt;
        let mut options = cap_std::fs::OpenOptions::new();
        options
            .read(true)
            .write(write)
            .create_new(create)
            .follow(FollowSymlinks::No)
            .nonblock(true)
            .mode(0o600);
        let file = self.dir.open_with(name, &options)?.into_std();
        self.verify_named(&file, name)?;
        Ok(file)
    }
    fn verify_active(&self, file: &File) -> io::Result<()> {
        self.verify_named(file, "audit.jsonl")
    }
    fn verify_named(&self, file: &File, name: &str) -> io::Result<()> {
        use cap_std::fs::MetadataExt as _;
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = self.dir.dir_metadata()?;
        let binding = self.root.symlink_metadata(".anvilyn")?;
        if !binding.is_dir()
            || binding.file_type().is_symlink()
            || dir.ino() != binding.ino()
            || dir.dev() != binding.dev()
            || dir.mode() & 0o077 != 0
        {
            return Err(denied());
        }
        let meta = file.metadata()?;
        let entry = self.dir.symlink_metadata(name)?;
        if !meta.is_file()
            || meta.nlink() != 1
            || meta.permissions().mode() & 0o077 != 0
            || entry.file_type().is_symlink()
            || meta.ino() != entry.ino()
            || meta.dev() != entry.dev()
        {
            return Err(denied());
        }
        Ok(())
    }
    fn create(&self, name: &str) -> io::Result<File> {
        self.open_file(name, true, true)
    }
    fn existing(&self, name: &str) -> io::Result<File> {
        self.open_file(name, false, false)
    }
    fn sync_directory(&self) -> io::Result<()> {
        use cap_std::fs::MetadataExt as _;
        use std::os::unix::fs::MetadataExt;
        // cap-std's traversal descriptor is O_PATH on Linux and cannot be fsynced.
        // Reopen the same directory relative to its retained capability, never an ambient path.
        let directory = self.dir.open(".")?.into_std();
        let opened = directory.metadata()?;
        let retained = self.dir.dir_metadata()?;
        if !opened.is_dir() || opened.ino() != retained.ino() || opened.dev() != retained.dev() {
            return Err(denied());
        }
        directory.sync_all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positional_receipt_cannot_pass_final_reset_validation() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        crate::Store::open(&root).unwrap();
        let raw = b"original";
        std::fs::write(root.join(".anvilyn/audit.jsonl"), raw).unwrap();
        let mut owner = OwnerStore::open(&root, true).unwrap();
        let hash = owner.snapshot().unwrap().sha256;
        let result = owner.recover_with("shape", &hash, b"{}\n", |stage| {
            if stage == "intent_synced" {
                let path = root.join(".anvilyn/recovery-shape.receipt.json");
                let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
                let a = serde_json::json!([
                    v["schema_version"],
                    v["archive"],
                    v["original_sha256"],
                    v["original_bytes"],
                    v["intent"]
                ]);
                std::fs::write(path, serde_json::to_vec(&a)?)?;
            }
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(owner.snapshot().unwrap().bytes, raw);
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_directory_sync_reopens_retained_capability_instead_of_syncing_o_path() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        crate::Store::open(&root).unwrap();
        let (private, _file) = PrivateFiles::open(&root, true).unwrap();
        assert!(
            private
                .dir
                .try_clone()
                .unwrap()
                .into_std_file()
                .sync_all()
                .is_err()
        );
        private.sync_directory().unwrap();
    }
    #[test]
    fn altered_snapshot_or_intent_before_reset_never_discards_original() {
        for name in ["recovery-check.jsonl", "recovery-check.receipt.json"] {
            let d = tempfile::tempdir().unwrap();
            let root = d.path().canonicalize().unwrap();
            crate::Store::open(&root).unwrap();
            let raw = b"original-raw";
            std::fs::write(root.join(".anvilyn/audit.jsonl"), raw).unwrap();
            let mut owner = OwnerStore::open(&root, true).unwrap();
            let hash = owner.snapshot().unwrap().sha256;
            let result = owner.recover_with("check", &hash, b"{}\n", |stage| {
                if stage == "intent_synced" {
                    std::fs::write(root.join(".anvilyn").join(name), b"changed")?;
                }
                Ok(())
            });
            assert!(result.is_err(), "changed {name} must block active reset");
            assert_eq!(owner.snapshot().unwrap().bytes, raw);
        }
    }
    #[test]
    fn transaction_failure_boundaries_preserve_original_or_verified_snapshot() {
        for stage in [
            "snapshot_created",
            "snapshot_verified",
            "intent_synced",
            "before_reset",
            "after_reset",
            "record_written",
        ] {
            let d = tempfile::tempdir().unwrap();
            crate::Store::open(d.path()).unwrap();
            let raw = b"secret-corrupt\xff";
            std::fs::write(d.path().join(".anvilyn/audit.jsonl"), raw).unwrap();
            let mut owner = OwnerStore::open(&d.path().canonicalize().unwrap(), true).unwrap();
            let hash = owner.snapshot().unwrap().sha256;
            assert!(
                owner
                    .recover_with("fault", &hash, b"{}\n", |point| if point == stage {
                        Err(io::Error::other("injected"))
                    } else {
                        Ok(())
                    })
                    .is_err()
            );
            if ["after_reset", "record_written"].contains(&stage) {
                assert_eq!(owner.archived("fault").unwrap().bytes, raw)
            } else {
                assert_eq!(owner.snapshot().unwrap().bytes, raw)
            }
        }
    }
}
