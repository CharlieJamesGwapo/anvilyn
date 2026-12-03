//! Private, bounded, process-safe append-only JSONL storage.
mod owner;
#[cfg(not(windows))]
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
#[cfg(not(windows))]
use cap_std::fs::{Dir, DirBuilder, OpenOptions};
use fs2::FileExt;
pub use owner::{MAX_EVIDENCE_BYTES, MAX_EVIDENCE_SOURCES, OwnerStore, RecoveryReceipt, Snapshot};
use serde_json::Value;
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{Arc, Mutex},
};

pub const MAX_LOG_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RECORD_BYTES: usize = 4096;
const TAIL_BYTES: u64 = 1024 * 1024;

#[derive(Clone)]
pub struct Store {
    file: Arc<Mutex<File>>,
    #[cfg(windows)]
    security: Arc<anvilyn_windows_security::PrivateAudit>,
}
impl Store {
    pub fn open(root: &Path) -> io::Result<Self> {
        #[cfg(windows)]
        let security = Arc::new(anvilyn_windows_security::PrivateAudit::open(root)?);
        #[cfg(windows)]
        let file = security.file().try_clone()?;
        #[cfg(not(windows))]
        let file = open_capability_file(root)?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() > MAX_LOG_BYTES {
            return Err(io::Error::other("invalid audit file"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            if meta.permissions().mode() & 0o077 != 0 || meta.nlink() != 1 {
                return Err(io::Error::other(
                    "audit file must be private and not hard-linked",
                ));
            }
        }
        let store = Self {
            file: Arc::new(Mutex::new(file)),
            #[cfg(windows)]
            security,
        };
        store.recent(1)?;
        Ok(store)
    }
    pub fn append(&self, record: &Value) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(record)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_RECORD_BYTES {
            return Err(io::Error::other("audit record too large"));
        }
        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("audit lock poisoned"))?;
        acquire_lock(&file, true)?;
        let result = (|| {
            #[cfg(windows)]
            self.security.verify()?;
            if file.metadata()?.len() + bytes.len() as u64 > MAX_LOG_BYTES {
                return Err(io::Error::other("audit capacity reached"));
            }
            validate_tail(&mut file)?;
            file.write_all(&bytes)?;
            file.sync_data()
        })();
        let unlock = FileExt::unlock(&*file);
        result.and(unlock)
    }
    pub fn recent(&self, limit: usize) -> io::Result<Vec<Value>> {
        if !(1..=200).contains(&limit) {
            return Err(io::Error::other("audit limit must be 1..200"));
        }
        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("audit lock poisoned"))?;
        acquire_lock(&file, false)?;
        let result = (|| {
            #[cfg(windows)]
            self.security.verify()?;
            let len = file.metadata()?.len();
            if len > MAX_LOG_BYTES {
                return Err(io::Error::other("audit capacity exceeded"));
            }
            let start = len.saturating_sub(TAIL_BYTES);
            file.seek(SeekFrom::Start(start))?;
            let mut bytes = Vec::new();
            (&mut *file).take(TAIL_BYTES + 1).read_to_end(&mut bytes)?;
            if start > 0 {
                let offset = bytes
                    .iter()
                    .position(|b| *b == b'\n')
                    .ok_or_else(|| io::Error::other("invalid audit tail"))?;
                bytes.drain(..=offset);
            }
            if !bytes.is_empty() && bytes.last() != Some(&b'\n') {
                return Err(io::Error::other("incomplete audit record"));
            }
            let text = std::str::from_utf8(&bytes)
                .map_err(|_| io::Error::other("invalid audit encoding"))?;
            text.lines()
                .rev()
                .take(limit)
                .map(|line| {
                    serde_json::from_str(line).map_err(|_| io::Error::other("invalid audit record"))
                })
                .collect()
        })();
        let unlock = FileExt::unlock(&*file);
        match (result, unlock) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), _) | (_, Err(e)) => Err(e),
        }
    }
}

#[cfg(not(windows))]
fn open_capability_file(root: &Path) -> io::Result<File> {
    let root = Dir::open_ambient_dir(root, cap_std::ambient_authority())?;
    let builder = {
        #[cfg(unix)]
        {
            use cap_std::fs::DirBuilderExt;
            let mut builder = DirBuilder::new();
            builder.mode(0o700);
            builder
        }
        #[cfg(not(unix))]
        {
            DirBuilder::new()
        }
    };
    match root.create_dir_with(".anvilyn", &builder) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    let dir = root.open_dir_nofollow(".anvilyn")?;
    #[cfg(unix)]
    {
        use cap_std::fs::PermissionsExt;
        if dir.dir_metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(io::Error::other("audit directory must be private (0700)"));
        }
    }
    let mut options = OpenOptions::new();
    options
        .read(true)
        .append(true)
        .create_new(true)
        .follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = match dir.open_with("audit.jsonl", &options) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let mut existing = OpenOptions::new();
            existing.read(true).append(true).follow(FollowSymlinks::No);
            dir.open_with("audit.jsonl", &existing)?
        }
        Err(e) => return Err(e),
    }
    .into_std();
    Ok(file)
}

fn acquire_lock(file: &File, exclusive: bool) -> io::Result<()> {
    let start = std::time::Instant::now();
    loop {
        let result = if exclusive {
            FileExt::try_lock_exclusive(file)
        } else {
            FileExt::try_lock_shared(file)
        };
        match result {
            Ok(()) => return Ok(()),
            Err(e)
                if e.raw_os_error() == fs2::lock_contended_error().raw_os_error()
                    || e.kind() == io::ErrorKind::WouldBlock =>
            {
                if start.elapsed() >= std::time::Duration::from_secs(1) {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "audit lock wait exceeded one second",
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                if start.elapsed() >= std::time::Duration::from_secs(1) {
                    return Err(e);
                }
            }
            Err(e) => return Err(e),
        }
    }
}

fn validate_tail(file: &mut File) -> io::Result<()> {
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(());
    }
    let size = len.min(MAX_RECORD_BYTES as u64 + 1) as usize;
    file.seek(SeekFrom::End(-(size as i64)))?;
    let mut tail = vec![0; size];
    file.read_exact(&mut tail)?;
    if tail.last() != Some(&b'\n') {
        return Err(io::Error::other("incomplete audit tail"));
    }
    let start = tail[..size - 1]
        .iter()
        .rposition(|b| *b == b'\n')
        .map_or(0, |i| i + 1);
    if size - start > MAX_RECORD_BYTES {
        return Err(io::Error::other("oversized audit tail"));
    }
    serde_json::from_slice::<Value>(&tail[start..size - 1])
        .map_err(|_| io::Error::other("invalid audit tail"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn roundtrip_newest_first_and_reopen() {
        let root = tempfile::tempdir().unwrap();
        let s = Store::open(root.path()).unwrap();
        s.append(&json!({"id":1})).unwrap();
        s.append(&json!({"id":2})).unwrap();
        assert_eq!(s.recent(1).unwrap(), vec![json!({"id":2})]);
        assert_eq!(
            Store::open(root.path()).unwrap().recent(2).unwrap(),
            vec![json!({"id":2}), json!({"id":1})]
        );
        assert!(s.recent(0).is_err());
        assert!(s.recent(201).is_err());
    }
    #[test]
    fn rejects_oversized_record_and_corrupt_tail() {
        let root = tempfile::tempdir().unwrap();
        let s = Store::open(root.path()).unwrap();
        assert!(s.append(&json!({"huge":"x".repeat(4096)})).is_err());
        std::fs::write(root.path().join(".anvilyn/audit.jsonl"), b"not-json\n").unwrap();
        assert!(s.recent(5).is_err());
    }
    #[test]
    fn truncated_tail_blocks_append_and_restart() {
        let root = tempfile::tempdir().unwrap();
        let s = Store::open(root.path()).unwrap();
        std::fs::write(
            root.path().join(".anvilyn/audit.jsonl"),
            b"{\"interrupted\":",
        )
        .unwrap();
        assert!(s.append(&json!({"must_not":"append"})).is_err());
        assert!(Store::open(root.path()).is_err());
        assert_eq!(
            std::fs::read(root.path().join(".anvilyn/audit.jsonl")).unwrap(),
            b"{\"interrupted\":"
        );
    }
    #[test]
    fn contended_audit_lock_fails_within_a_bounded_wait() {
        let root = tempfile::tempdir().unwrap();
        let s = Store::open(root.path()).unwrap();
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(root.path().join(".anvilyn/audit.jsonl"))
            .unwrap();
        FileExt::lock_exclusive(&file).unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            FileExt::unlock(&file).unwrap();
        });
        let start = std::time::Instant::now();
        let result = s.append(&json!({"test":true}));
        release.join().unwrap();
        assert!(
            result.is_err(),
            "contended operation must time out rather than append after lock release"
        );
        assert!(start.elapsed() < std::time::Duration::from_secs(3));
        // Timeout occurs before writing; an owner may retry only that failure safely.
        assert!(s.recent(10).unwrap().is_empty());
        s.append(&json!({"resumed":true})).unwrap();
        assert_eq!(s.recent(10).unwrap(), vec![json!({"resumed":true})]);
    }
    #[test]
    fn contended_startup_refuses_within_the_same_budget_without_mutation() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        store.append(&json!({"retained":true})).unwrap();
        let path = root.path().join(".anvilyn/audit.jsonl");
        let before = std::fs::read(&path).unwrap();
        let held = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        FileExt::lock_exclusive(&held).unwrap();
        let start = std::time::Instant::now();
        let result = Store::open(root.path());
        assert!(start.elapsed() < std::time::Duration::from_secs(3));
        let error = result
            .err()
            .expect("startup must refuse a contended validation lock");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(error.to_string(), "audit lock wait exceeded one second");
        FileExt::unlock(&held).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            Store::open(root.path()).unwrap().recent(10).unwrap(),
            vec![json!({"retained":true})]
        );
    }
    #[test]
    fn concurrent_writers_keep_whole_records() {
        let root = tempfile::tempdir().unwrap();
        // Startup also validates the tail under the same bounded read lock.
        // Prepare independent handles before the hot-writer phase; startup contention
        // is tested separately and must not be mistaken for record corruption.
        let stores = (0..4)
            .map(|_| Store::open(root.path()).unwrap())
            .collect::<Vec<_>>();
        std::thread::scope(|scope| {
            for (i, s) in stores.into_iter().enumerate() {
                scope.spawn(move || {
                    for j in 0..20 {
                        // Independent hot writers can legitimately exhaust the one-second
                        // OS-lock budget on a loaded runner. Only TimedOut is retryable:
                        // acquisition failed before mutation; every other error stays fatal.
                        let deadline =
                            std::time::Instant::now() + std::time::Duration::from_secs(10);
                        loop {
                            match s.append(&json!({"i":i,"j":j})) {
                                Ok(()) => break,
                                Err(error)
                                    if error.kind() == io::ErrorKind::TimedOut
                                        && error.to_string()
                                            == "audit lock wait exceeded one second"
                                        && std::time::Instant::now() < deadline => {}
                                Err(error) => panic!("audit append failed: {error}"),
                            }
                        }
                    }
                });
            }
        });
        let records = Store::open(root.path()).unwrap().recent(100).unwrap();
        assert_eq!(records.len(), 80);
        // Require every exact record once, not just 80 syntactically valid lines.
        for i in 0..4 {
            for j in 0..20 {
                let expected = json!({"i":i,"j":j});
                assert_eq!(
                    records.iter().filter(|record| **record == expected).count(),
                    1
                );
            }
        }
    }
    #[cfg(unix)]
    #[test]
    fn private_permissions_and_no_symlink_storage() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        symlink(outside.path(), root.path().join(".anvilyn")).unwrap();
        assert!(Store::open(root.path()).is_err());
        let clean = tempfile::tempdir().unwrap();
        let _s = Store::open(clean.path()).unwrap();
        assert_eq!(
            std::fs::metadata(clean.path().join(".anvilyn"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(clean.path().join(".anvilyn/audit.jsonl"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        let other = tempfile::tempdir().unwrap();
        std::fs::create_dir(other.path().join(".anvilyn")).unwrap();
        std::fs::set_permissions(
            other.path().join(".anvilyn"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        let secret = outside.path().join("secret");
        std::fs::write(&secret, "untouched").unwrap();
        symlink(&secret, other.path().join(".anvilyn/audit.jsonl")).unwrap();
        assert!(Store::open(other.path()).is_err());
        assert_eq!(std::fs::read_to_string(secret).unwrap(), "untouched");
    }
}
