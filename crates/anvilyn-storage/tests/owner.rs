use anvilyn_storage::{OwnerStore, Store};
use serde_json::json;
use std::fs;
fn record() -> Vec<u8> {
    b"{\"timestamp_ms\":1,\"operation\":\"audit_recover\",\"outcome\":\"success\",\"duration_ms\":0}\n".to_vec()
}
#[test]
fn inspection_and_recovery_never_create_missing_storage() {
    let d = tempfile::tempdir().unwrap();
    assert!(OwnerStore::open(&d.path().canonicalize().unwrap(), false).is_err());
    assert!(OwnerStore::open(&d.path().canonicalize().unwrap(), true).is_err());
    assert!(!d.path().join(".anvilyn").exists());
}
#[test]
fn recovery_preserves_exact_corruption_and_existing_writer_can_resume() {
    let d = tempfile::tempdir().unwrap();
    let writer = Store::open(d.path()).unwrap();
    fs::write(
        d.path().join(".anvilyn/audit.jsonl"),
        b"private-canary\xff{truncated",
    )
    .unwrap();
    let mut owner = OwnerStore::open(&d.path().canonicalize().unwrap(), true).unwrap();
    let before = owner.snapshot().unwrap();
    let receipt = owner.recover("case-1", &before.sha256, &record()).unwrap();
    assert_eq!(
        fs::read(d.path().join(".anvilyn").join(&receipt.archive)).unwrap(),
        before.bytes
    );
    assert_eq!(owner.archived("case-1").unwrap().bytes, before.bytes);
    assert_eq!(owner.snapshot().unwrap().bytes, record());
    writer.append(&json!({"after":"recovery"})).unwrap();
    assert_eq!(writer.recent(10).unwrap().len(), 2);
    let current = owner.snapshot().unwrap().sha256;
    assert!(owner.recover("case-1", &current, &record()).is_err());
}
#[test]
fn stale_hash_readonly_mode_and_unsafe_labels_cannot_mutate() {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    s.append(&json!({"id":1})).unwrap();
    let mut r = OwnerStore::open(&d.path().canonicalize().unwrap(), false).unwrap();
    let before = r.snapshot().unwrap();
    assert!(r.recover("case", &before.sha256, &record()).is_err());
    let mut r = OwnerStore::open(&d.path().canonicalize().unwrap(), true).unwrap();
    assert!(r.recover("case", &"0".repeat(64), &record()).is_err());
    for name in ["../bad", "", "x/y", "CON:", "Upper", "a.b"] {
        assert!(r.recover(name, &before.sha256, &record()).is_err());
    }
    assert_eq!(r.snapshot().unwrap().bytes, before.bytes);
    assert_eq!(fs::read_dir(d.path().join(".anvilyn")).unwrap().count(), 1);
}
#[test]
fn collision_or_tampered_archive_receipt_fails_closed() {
    let d = tempfile::tempdir().unwrap();
    Store::open(d.path()).unwrap();
    let mut r = OwnerStore::open(&d.path().canonicalize().unwrap(), true).unwrap();
    let b = r.snapshot().unwrap();
    fs::write(
        d.path().join(".anvilyn/recovery-taken.receipt.json"),
        b"existing",
    )
    .unwrap();
    assert!(r.recover("taken", &b.sha256, &record()).is_err());
    assert_eq!(r.snapshot().unwrap().bytes, b.bytes);
    r.recover("ok", &b.sha256, &record()).unwrap();
    fs::write(d.path().join(".anvilyn/recovery-ok.jsonl"), b"tampered").unwrap();
    assert!(r.archived("ok").is_err());
}
#[cfg(unix)]
#[test]
fn unix_maintenance_rejects_links_and_insecure_modes_and_creates_private_snapshots() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let d = tempfile::tempdir().unwrap();
    Store::open(d.path()).unwrap();
    let mut r = OwnerStore::open(&d.path().canonicalize().unwrap(), true).unwrap();
    let b = r.snapshot().unwrap();
    r.recover("private", &b.sha256, &record()).unwrap();
    for n in ["recovery-private.jsonl", "recovery-private.receipt.json"] {
        assert_eq!(
            fs::metadata(d.path().join(".anvilyn").join(n))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    fs::set_permissions(
        d.path().join(".anvilyn/audit.jsonl"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    assert!(r.snapshot().is_err());
    assert!(OwnerStore::open(&d.path().canonicalize().unwrap(), true).is_err());
    let d = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    symlink(out.path(), d.path().join(".anvilyn")).unwrap();
    assert!(OwnerStore::open(&d.path().canonicalize().unwrap(), true).is_err());
}
#[test]
fn competing_recoveries_cannot_both_use_the_same_old_digest() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    Store::open(&root).unwrap();
    fs::write(root.join(".anvilyn/audit.jsonl"), b"old-corrupt").unwrap();
    let sha = OwnerStore::open(&root, false)
        .unwrap()
        .snapshot()
        .unwrap()
        .sha256;
    let barrier = std::sync::Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for name in ["first", "second"] {
            let root = &root;
            let sha = &sha;
            let barrier = &barrier;
            handles.push(scope.spawn(move || {
                let mut s = OwnerStore::open(root, true).unwrap();
                barrier.wait();
                s.recover(name, sha, &record()).is_ok()
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|b| **b).count(), 1);
    assert_eq!(fs::read_dir(root.join(".anvilyn")).unwrap().count(), 3);
}
#[test]
fn archive_receipts_must_be_objects_with_unique_named_fields() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    Store::open(&root).unwrap();
    let mut owner = OwnerStore::open(&root, true).unwrap();
    let hash = owner.snapshot().unwrap().sha256;
    owner.recover("shape", &hash, &record()).unwrap();
    let path = root.join(".anvilyn/recovery-shape.receipt.json");
    let v: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let arr = serde_json::json!([
        v["schema_version"],
        v["archive"],
        v["original_sha256"],
        v["original_bytes"],
        v["intent"]
    ]);
    fs::write(&path, serde_json::to_vec(&arr).unwrap()).unwrap();
    assert!(owner.archived("shape").is_err());
}
#[cfg(unix)]
#[test]
fn maintenance_refuses_active_and_evidence_hardlinks_or_final_symlinks() {
    use std::os::unix::fs::symlink;
    for name in [
        "audit.jsonl",
        "recovery-link.jsonl",
        "recovery-link.receipt.json",
    ] {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        Store::open(&root).unwrap();
        let mut owner = OwnerStore::open(&root, true).unwrap();
        let hash = owner.snapshot().unwrap().sha256;
        owner.recover("link", &hash, &record()).unwrap();
        fs::hard_link(root.join(".anvilyn").join(name), root.join("second-link")).unwrap();
        if name == "audit.jsonl" {
            assert!(owner.snapshot().is_err())
        } else {
            assert!(owner.archived("link").is_err())
        }
    }
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::create_dir(root.join(".anvilyn")).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(root.join(".anvilyn"), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(outside.path().join("source"), b"private").unwrap();
    fs::set_permissions(
        outside.path().join("source"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    symlink(
        outside.path().join("source"),
        root.join(".anvilyn/audit.jsonl"),
    )
    .unwrap();
    assert!(OwnerStore::open(&root, false).is_err());
}

#[cfg(unix)]
#[test]
fn archive_and_intent_final_symlinks_are_rejected_without_touching_targets() {
    use std::os::unix::fs::symlink;
    for name in ["recovery-link.jsonl", "recovery-link.receipt.json"] {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        let out = tempfile::tempdir().unwrap();
        Store::open(&root).unwrap();
        let mut owner = OwnerStore::open(&root, true).unwrap();
        let hash = owner.snapshot().unwrap().sha256;
        owner.recover("link", &hash, &record()).unwrap();
        let source = root.join(".anvilyn").join(name);
        let target = out.path().join("preserved");
        fs::rename(&source, &target).unwrap();
        let before = fs::read(&target).unwrap();
        symlink(&target, &source).unwrap();
        assert!(owner.archived("link").is_err());
        assert_eq!(fs::read(target).unwrap(), before);
    }
}
