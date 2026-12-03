use anvilyn_audit::{Audit, Outcome, health, recover, verify};
use std::fs;
fn setup() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    Audit::open(&root)
        .unwrap()
        .record("project_inspect", Outcome::Success, 0)
        .unwrap();
    (d, root)
}
#[test]
fn selected_active_and_snapshots_have_private_ordinal_summaries_without_mutation() {
    let (_d, root) = setup();
    let original = fs::read(root.join(".anvilyn/audit.jsonl")).unwrap();
    let digest = health(&root, None).sha256.unwrap();
    recover(&root, "private-label", &digest).unwrap();
    let active = fs::read(root.join(".anvilyn/audit.jsonl")).unwrap();
    let report = verify(&root, true, &["private-label".into()]);
    assert!(report.verified);
    let v = serde_json::to_value(&report).unwrap();
    assert_eq!(v["status"], "verified");
    assert_eq!(v["sources"][0]["kind"], "active");
    assert_eq!(v["sources"][1]["kind"], "recovery_snapshot");
    assert_eq!(v["sources"][1]["snapshot_integrity"], true);
    assert_eq!(v["sources"][1]["valid_records"], 1);
    assert_eq!(v["mutation_performed"], false);
    for private in [
        "private-label",
        &digest,
        root.to_str().unwrap(),
        "project_inspect",
        "timestamp_ms",
    ] {
        assert!(
            !v.to_string().contains(private),
            "must not disclose {private}"
        );
    }
    assert_eq!(fs::read(root.join(".anvilyn/audit.jsonl")).unwrap(), active);
    assert_eq!(
        fs::read(root.join(".anvilyn/recovery-private-label.jsonl")).unwrap(),
        original
    );
}
#[test]
fn preserved_corrupt_raw_history_is_not_schema_verification_success() {
    let (_d, root) = setup();
    fs::write(root.join(".anvilyn/audit.jsonl"), b"PRIVATE_CANARY\xff").unwrap();
    recover(&root, "corrupt", &health(&root, None).sha256.unwrap()).unwrap();
    let good = verify(&root, true, &[]);
    assert!(
        good.verified,
        "unselected corrupt snapshot is not inspected"
    );
    let report = verify(&root, false, &["corrupt".into()]);
    assert!(!report.verified);
    let v = serde_json::to_value(report).unwrap();
    assert_eq!(v["status"], "invalid_records");
    assert_eq!(v["sources"][0]["snapshot_integrity"], true);
    assert_eq!(v["sources"][0]["invalid_records"], 1);
    assert!(!v.to_string().contains("PRIVATE_CANARY"));
}
#[test]
fn input_storage_and_integrity_failures_never_become_partial_success() {
    let (d, root) = setup();
    for (active, labels) in [
        (false, vec![]),
        (false, vec!["../PRIVATE_INPUT".into()]),
        (true, vec!["same".into(), "same".into()]),
        (true, (0..16).map(|i| format!("a{i}")).collect()),
    ] {
        let v = serde_json::to_value(verify(&root, active, &labels)).unwrap();
        assert_eq!(v["status"], "invalid_request");
        assert_eq!(v["verified"], false);
        assert_eq!(v["sources"], serde_json::json!([]));
        assert!(!v.to_string().contains("PRIVATE_INPUT"));
    }
    recover(&root, "changed", &health(&root, None).sha256.unwrap()).unwrap();
    fs::write(
        root.join(".anvilyn/recovery-changed.jsonl"),
        b"CHANGED_PRIVATE",
    )
    .unwrap();
    let v = serde_json::to_value(verify(&root, true, &["changed".into()])).unwrap();
    assert!(!v["verified"].as_bool().unwrap());
    assert_eq!(v["sources"], serde_json::json!([]));
    assert!(!v.to_string().contains("CHANGED_PRIVATE"));
    drop(d);
    let missing = tempfile::tempdir().unwrap();
    let v =
        serde_json::to_value(verify(&missing.path().canonicalize().unwrap(), true, &[])).unwrap();
    assert_eq!(v["status"], "missing");
    assert!(!missing.path().join(".anvilyn").exists());
}
#[test]
fn every_record_uses_strict_schema_not_just_recent_tail() {
    let (_d, root) = setup();
    let good = fs::read(root.join(".anvilyn/audit.jsonl")).unwrap();
    for bad in [b"[1,\"runtime_stop\",\"success\",0]\n".as_slice(),b"{\"timestamp_ms\":true,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0}\n",b"{\"timestamp_ms\":1,\"operation\":\"runtime_stop\",\"outcome\":{\"success\":null},\"duration_ms\":0}\n",b"{\"timestamp_ms\":1,\"timestamp_ms\":2,\"operation\":\"runtime_stop\",\"outcome\":\"success\",\"duration_ms\":0}\n",b"{\"timestamp_ms\":1,\"operation\":\"PRIVATE_OPERATION\",\"outcome\":\"success\",\"duration_ms\":0}\n",b"{}",b"\n"] {
        let mut raw=bad.to_vec();raw.extend(good.repeat(201));
        fs::write(root.join(".anvilyn/audit.jsonl"),&raw).unwrap();
        let report=verify(&root,true,&[]);
        assert!(!report.verified);
        assert!(report.sources[0].invalid_records>=1);
        assert!(!serde_json::to_string(&report).unwrap().contains("PRIVATE_OPERATION"));
        assert_eq!(fs::read(root.join(".anvilyn/audit.jsonl")).unwrap(),raw);
    }
}
