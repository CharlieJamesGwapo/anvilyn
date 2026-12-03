use anvilyn_audit::{Audit, health, recover};

use std::fs;
fn root() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}
#[test]
fn health_is_existing_only_and_scans_all_records_without_echo() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "missing");
    assert!(!d.path().join(".anvilyn").exists());
    let a = Audit::open(&path).unwrap();
    a.record("project_inspect", anvilyn_audit::Outcome::Success, 0)
        .unwrap();
    let before = fs::read(path.join(".anvilyn/audit.jsonl")).unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "healthy");
    assert_eq!(h.valid_records, 1);
    assert_eq!(fs::read(path.join(".anvilyn/audit.jsonl")).unwrap(), before);
    let good = String::from_utf8(before).unwrap();
    fs::write(
        path.join(".anvilyn/audit.jsonl"),
        format!("{{\"secret\":\"PRIVATE_CANARY\"}}\n{}", good.repeat(201)),
    )
    .unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "invalid_records");
    assert_eq!(h.invalid_records, 1);
    assert_eq!(h.valid_records, 201);
    assert!(
        !serde_json::to_string(&h)
            .unwrap()
            .contains("PRIVATE_CANARY")
    );
}
#[test]
fn recovery_receipt_proves_snapshot_not_historical_authenticity_and_runtime_resumes() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    Audit::open(&path).unwrap();
    let raw = b"{\"secret\":\"PRIVATE_CANARY\"}\xff";
    fs::write(path.join(".anvilyn/audit.jsonl"), raw).unwrap();
    let h = health(&path, None);
    assert!(!h.ready);
    let v = recover(&path, "manual", h.sha256.as_ref().unwrap()).unwrap();
    assert_eq!(v.original_bytes, raw.len() as u64);
    let archive = health(&path, Some("manual"));
    assert_eq!(archive.status, "preserved_snapshot");
    assert_eq!(archive.snapshot_integrity, Some(true));
    assert_eq!(archive.invalid_records, 1);
    assert_eq!(health(&path, None).status, "healthy");
    let recent = Audit::open(&path).unwrap().recent(10).unwrap();
    assert_eq!(recent["records"][0]["operation"], "audit_recover");
    assert!(!recent.to_string().contains("PRIVATE_CANARY"));
}
#[test]
fn duplicates_unknown_operations_extra_fields_and_incomplete_lines_are_invalid() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    Audit::open(&path).unwrap();
    for raw in [b"{}\n".as_slice(),b"{\"timestamp_ms\":1,\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0}\n",b"{\"timestamp_ms\":1,\"operation\":\"untrusted\",\"outcome\":\"success\",\"duration_ms\":0}\n",b"{\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0,\"extra\":1}\n",b"{\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0}"] {
  fs::write(path.join(".anvilyn/audit.jsonl"),raw).unwrap();let value=serde_json::to_value(health(&path,None)).unwrap();assert_eq!(value["status"],"invalid_records");assert_eq!(value["ready"],false);
 }
}
#[test]
fn capacity_boundary_and_oversized_storage_are_distinct() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    Audit::open(&path).unwrap();
    let row=b"{\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0}";
    let mut padded = row.to_vec();
    padded.resize(4095, b' ');
    padded.push(b'\n');
    let full = padded.repeat(4096);
    let active = path.join(".anvilyn/audit.jsonl");
    fs::write(&active, padded.repeat(4000)).unwrap();
    assert_eq!(health(&path, None).status, "near_capacity");
    fs::write(&active, &full).unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "capacity_reached");
    assert!(!h.ready);
    assert_eq!(h.valid_records, 4096);
    let recovered = recover(&path, "capacity", h.sha256.as_ref().unwrap()).unwrap();
    assert_eq!(recovered.original_bytes, 16 * 1024 * 1024);
    assert_eq!(
        fs::read(path.join(".anvilyn/recovery-capacity.jsonl")).unwrap(),
        full
    );
    fs::OpenOptions::new()
        .write(true)
        .open(&active)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "inspection_limit");
    assert!(h.sha256.is_none());
}
#[test]
fn busy_health_does_not_create_recovery_evidence_or_append() {
    use fs2::FileExt;
    let d = root();
    let path = d.path().canonicalize().unwrap();
    Audit::open(&path).unwrap();
    let active = path.join(".anvilyn/audit.jsonl");
    let before = fs::read(&active).unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&active)
        .unwrap();
    held.lock_exclusive().unwrap();
    let h = health(&path, None);
    assert_eq!(h.status, "busy");
    FileExt::unlock(&held).unwrap();
    assert_eq!(fs::read(&active).unwrap(), before);
    assert_eq!(fs::read_dir(path.join(".anvilyn")).unwrap().count(), 1);
}
#[test]
fn metadata_requires_named_object_and_string_outcome_and_inputs_validate_before_open() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    Audit::open(&path).unwrap();
    for raw in [b"[1,\"runtime_start\",\"success\",0]\n".as_slice(),b"{\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":{\"success\":null},\"duration_ms\":0}\n"] {fs::write(path.join(".anvilyn/audit.jsonl"),raw).unwrap();assert_eq!(health(&path,None).status,"invalid_records");}
    assert!(matches!(
        recover(&path.join("missing"), "../BAD", "invalid"),
        Err(anvilyn_core::Error::InvalidInput(_))
    ));
}
#[test]
fn normal_invocation_writer_cannot_impersonate_recovery_event() {
    let d = root();
    let path = d.path().canonicalize().unwrap();
    let audit = Audit::open(&path).unwrap();
    audit
        .record("audit_recover", anvilyn_audit::Outcome::Started, 0)
        .unwrap();
    audit
        .record("audit_recover", anvilyn_audit::Outcome::Denied, 0)
        .unwrap();
    let rows = audit.recent(10).unwrap();
    assert!(
        rows["records"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["operation"] == "unknown")
    );
}

#[test]
fn recovery_request_is_validated_before_opening_a_missing_store() {
    let d = root();
    assert!(matches!(
        recover(&d.path().join("missing"), "../BAD", "invalid"),
        Err(anvilyn_core::Error::InvalidInput(_))
    ));
}
