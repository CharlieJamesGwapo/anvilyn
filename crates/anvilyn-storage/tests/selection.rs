use anvilyn_storage::{OwnerStore, Store};
use std::fs;
fn setup() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    Store::open(&root).unwrap();
    (d, root)
}
#[test]
fn selection_has_explicit_bounds_unique_labels_and_single_bounded_shared_lock() {
    use fs2::FileExt;
    let (_d, root) = setup();
    let mut owner = OwnerStore::open(&root, true).unwrap();
    let sha = owner.snapshot().unwrap().sha256;
    owner.recover("one", &sha, b"{}\n").unwrap();
    let mut reader = OwnerStore::open(&root, false).unwrap();
    let set = reader.selected(true, &["one".into()]).unwrap();
    assert_eq!(set.len(), 2);
    assert_eq!(set[0].bytes, b"{}\n");
    assert!(set[1].bytes.is_empty());
    assert!(OwnerStore::validate_selection(false, &[]).is_err());
    assert!(OwnerStore::validate_selection(false, &["one".into(), "one".into()]).is_err());
    assert!(OwnerStore::validate_selection(true, &["../one".into()]).is_err());
    assert!(
        OwnerStore::validate_selection(true, &(0..16).map(|i| format!("l{i}")).collect::<Vec<_>>())
            .is_err()
    );
    assert!(
        OwnerStore::validate_selection(
            false,
            &(0..16).map(|i| format!("l{i}")).collect::<Vec<_>>()
        )
        .is_ok()
    );
    let held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.join(".anvilyn/audit.jsonl"))
        .unwrap();
    held.lock_exclusive().unwrap();
    let start = std::time::Instant::now();
    let err = reader.selected(true, &[]).err().unwrap();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert!(start.elapsed() < std::time::Duration::from_secs(3));
    FileExt::unlock(&held).unwrap();
    assert_eq!(fs::read_dir(root.join(".anvilyn")).unwrap().count(), 3);
}
#[test]
fn aggregate_byte_limit_and_each_source_bound_are_enforced_before_success() {
    let (_d, root) = setup();
    let active = root.join(".anvilyn/audit.jsonl");
    let mut owner = OwnerStore::open(&root, true).unwrap();
    for label in ["one", "two"] {
        fs::write(&active, vec![b' '; 16 * 1024 * 1024]).unwrap();
        let sha = owner.snapshot().unwrap().sha256;
        owner.recover(label, &sha, b"{}\n").unwrap();
    }
    let mut reader = OwnerStore::open(&root, false).unwrap();
    assert_eq!(
        reader
            .selected(false, &["one".into(), "two".into()])
            .unwrap()
            .iter()
            .map(|s| s.bytes.len())
            .sum::<usize>(),
        32 * 1024 * 1024
    );
    assert_eq!(
        reader
            .selected(true, &["one".into(), "two".into()])
            .err()
            .unwrap()
            .kind(),
        std::io::ErrorKind::InvalidData
    );
    fs::OpenOptions::new()
        .write(true)
        .open(&active)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    assert_eq!(
        reader.selected(true, &[]).err().unwrap().kind(),
        std::io::ErrorKind::InvalidData
    );
}
#[test]
fn malformed_or_missing_receipt_fails_even_with_valid_active_history() {
    let (_d, root) = setup();
    let mut owner = OwnerStore::open(&root, true).unwrap();
    let sha = owner.snapshot().unwrap().sha256;
    owner.recover("one", &sha, b"{}\n").unwrap();
    let receipt = root.join(".anvilyn/recovery-one.receipt.json");
    let before = fs::read(&receipt).unwrap();
    for raw in [
        b"[]".as_slice(),
        b"{}",
        b"{\"schema_version\":1,\"schema_version\":1}",
        b"PRIVATE_MALFORMED",
    ] {
        fs::write(&receipt, raw).unwrap();
        assert!(
            OwnerStore::open(&root, false)
                .unwrap()
                .selected(true, &["one".into()])
                .is_err()
        );
        assert_eq!(fs::read(&receipt).unwrap(), raw);
    }
    fs::write(&receipt, &before).unwrap();
    let retained = root.join("retained-selected-intent.json");
    fs::rename(&receipt, &retained).unwrap();
    let error = OwnerStore::open(&root, false)
        .unwrap()
        .selected(true, &["one".into()])
        .err()
        .unwrap();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(fs::read(&retained).unwrap(), before);
    fs::rename(&retained, &receipt).unwrap();
    assert!(
        OwnerStore::open(&root, false)
            .unwrap()
            .selected(false, &["missing".into()])
            .is_err()
    );
}
#[test]
fn existing_anchor_is_required_and_unselected_files_are_not_discovered() {
    let (_d, root) = setup();
    let mut owner = OwnerStore::open(&root, true).unwrap();
    let sha = owner.snapshot().unwrap().sha256;
    owner.recover("one", &sha, b"{}\n").unwrap();
    fs::write(
        root.join(".anvilyn/recovery-unselected.jsonl"),
        b"unselected-private",
    )
    .unwrap();
    assert!(owner.selected(false, &["one".into()]).is_ok());
    // Keep every byte: move the anchor aside, never delete it.
    drop(owner);
    fs::rename(
        root.join(".anvilyn/audit.jsonl"),
        root.join(".anvilyn/retained-active.jsonl"),
    )
    .unwrap();
    assert!(OwnerStore::open(&root, false).is_err());
    assert_eq!(
        fs::read(root.join(".anvilyn/retained-active.jsonl")).unwrap(),
        b"{}\n"
    );
}
#[cfg(unix)]
#[test]
fn selected_sources_refuse_insecure_modes_hardlinks_and_symlinks() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    for name in ["recovery-one.jsonl", "recovery-one.receipt.json"] {
        for change in ["mode", "hardlink", "symlink"] {
            let (_d, root) = setup();
            let mut owner = OwnerStore::open(&root, true).unwrap();
            let sha = owner.snapshot().unwrap().sha256;
            owner.recover("one", &sha, b"{}\n").unwrap();
            let file = root.join(".anvilyn").join(name);
            let original = fs::read(&file).unwrap();
            let retained = root.join("retained-evidence");
            match change {
                "mode" => fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap(),
                "hardlink" => fs::hard_link(&file, &retained).unwrap(),
                _ => {
                    fs::rename(&file, &retained).unwrap();
                    symlink(&retained, &file).unwrap();
                }
            }
            assert!(owner.selected(false, &["one".into()]).is_err());
            assert_eq!(fs::read(&file).unwrap(), original);
        }
    }
}
