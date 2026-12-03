//! Owner diagnostics and recovery. No Runtime bootstrap, repair or raw data output.
use super::{Outcome, Record, known};
use anvilyn_core::{Error, Result};
use anvilyn_storage::{MAX_LOG_BYTES, OwnerStore, RecoveryReceipt};
use serde::Serialize;
use std::{io, path::Path};
#[derive(Debug, Serialize)]
pub struct HealthReport {
    pub schema_version: u32,
    pub scope: &'static str,
    pub source: &'static str,
    pub status: &'static str,
    pub ready: bool,
    pub severity: &'static str,
    pub code: &'static str,
    pub remediation: &'static str,
    pub bytes: Option<u64>,
    pub sha256: Option<String>,
    pub valid_records: usize,
    pub invalid_records: usize,
    pub remaining_bytes: Option<u64>,
    pub snapshot_integrity: Option<bool>,
    pub mutation_performed: bool,
    pub not_assessed: Vec<&'static str>,
}
impl HealthReport {
    fn new(archive: bool) -> Self {
        Self {
            schema_version: 1,
            scope: "owner_audit_health",
            source: if archive { "archive" } else { "active" },
            status: "unavailable",
            ready: false,
            severity: "error",
            code: "audit_unavailable",
            remediation: "Review configuration, private audit permissions and retained evidence; do not delete history or relax security.",
            bytes: None,
            sha256: None,
            valid_records: 0,
            invalid_records: 0,
            remaining_bytes: None,
            snapshot_integrity: None,
            mutation_performed: false,
            not_assessed: vec![
                "record_authenticity",
                "historical_completeness",
                "reset_completion",
                "future_write_success",
                "power_loss_durability",
                "client_connectivity",
            ],
        }
    }
}
/// Full bounded schema scan. Missing/insecure storage remains untouched.
pub fn health(root: &Path, archive: Option<&str>) -> HealthReport {
    let mut report = HealthReport::new(archive.is_some());
    if archive.is_some_and(|label| OwnerStore::validate_label(label).is_err()) {
        report.status = "invalid_request";
        report.code = "audit_archive_label_invalid";
        return report;
    }
    let snapshot = (|| {
        let mut store = OwnerStore::open(root, false)?;
        match archive {
            Some(label) => store.archived(label),
            None => store.snapshot(),
        }
    })();
    let snapshot = match snapshot {
        Ok(v) => v,
        Err(e) => {
            report.status = match e.kind() {
                io::ErrorKind::NotFound => "missing",
                io::ErrorKind::TimedOut => "busy",
                io::ErrorKind::InvalidData => "inspection_limit",
                _ => "insecure_or_unavailable",
            };
            report.code = match report.status {
                "missing" => "audit_missing",
                "busy" => "audit_busy",
                "inspection_limit" => "audit_inspection_limit",
                _ => "audit_security_or_io_failure",
            };
            return report;
        }
    };
    let bytes = &snapshot.bytes;
    report.bytes = Some(bytes.len() as u64);
    report.sha256 = Some(snapshot.sha256);
    report.remaining_bytes = Some(MAX_LOG_BYTES.saturating_sub(bytes.len() as u64));
    (report.valid_records, report.invalid_records) = record_counts(bytes);
    if archive.is_some() {
        report.snapshot_integrity = Some(true);
        report.status = "preserved_snapshot";
        report.ready = true;
        report.severity = if report.invalid_records > 0 {
            "warning"
        } else {
            "info"
        };
        report.code = "snapshot_hash_matches_intent";
        report.remediation = "Private raw snapshot matches its intent receipt; this does not attest reset completion, valid records, origin or historical completeness.";
    } else if report.invalid_records > 0 {
        report.status = "invalid_records";
        report.code = "audit_invalid_records";
        report.remediation = "Stop affected work; review health digest and use explicit owner recovery to preserve raw history before starting fresh. No automatic repair is performed.";
    } else if bytes.len() as u64 == MAX_LOG_BYTES {
        report.status = "capacity_reached";
        report.code = "audit_capacity_reached";
        report.remediation = "Use explicit owner recovery with this exact digest and a new archive label; keep the private snapshot and intent receipt.";
    } else {
        report.ready = true;
        report.status = if bytes.len() as u64 >= MAX_LOG_BYTES * 9 / 10 {
            "near_capacity"
        } else {
            "healthy"
        };
        report.severity = if report.status == "near_capacity" {
            "warning"
        } else {
            "info"
        };
        report.code = if report.status == "near_capacity" {
            "audit_capacity_warning"
        } else {
            "audit_schema_valid"
        };
        report.remediation = "No repair required. Review remaining capacity and preserve snapshots; successful future writes are not guaranteed.";
    }
    report
}
/// Explicit owner path; the caller must enforce write consent and configured audit access.
pub fn recover(root: &Path, label: &str, expected: &str) -> Result<RecoveryReceipt> {
    OwnerStore::validate_request(label, expected)
        .map_err(|_| Error::InvalidInput("invalid audit recovery label or digest".into()))?;
    let record = Record {
        timestamp_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| Error::Storage("system clock predates epoch".into()))?
            .as_millis()
            .min(u64::MAX as u128) as u64,
        operation: "audit_recover".into(),
        outcome: Outcome::Success,
        duration_ms: 0,
    };
    let mut bytes = serde_json::to_vec(&record)
        .map_err(|_| Error::Storage("recovery record serialization failed".into()))?;
    bytes.push(b'\n');
    OwnerStore::open(root,true).and_then(|mut s|s.recover(label,expected,&bytes)).map_err(|_|Error::Storage("owner recovery failed; retain all snapshot and intent evidence and reassess audit health".into()))
}

/// Shared strict full-history schema scan; no decoded fields escape this boundary.
pub(crate) fn record_counts(bytes: &[u8]) -> (usize, usize) {
    let (mut valid, mut invalid) = (0, 0);
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        if line.last() == Some(&b'\n')
            && line.len() <= 4096
            && serde_json::from_slice::<Record>(line).is_ok_and(|r| known(&r.operation))
        {
            valid += 1;
        } else {
            invalid += 1;
        }
    }
    (valid, invalid)
}
