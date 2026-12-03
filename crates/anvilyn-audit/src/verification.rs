//! Offline selected-store verification. Reports never contain source identifiers or raw digests.
use anvilyn_storage::{MAX_EVIDENCE_BYTES, MAX_EVIDENCE_SOURCES, MAX_LOG_BYTES, OwnerStore};
use serde::Serialize;
use std::{io, path::Path};

#[derive(Debug, Serialize)]
pub struct SourceVerification {
    pub ordinal: usize,
    pub kind: &'static str,
    pub bytes: u64,
    pub valid_records: usize,
    pub invalid_records: usize,
    pub snapshot_integrity: Option<bool>,
}
#[derive(Debug, Serialize)]
pub struct VerificationReport {
    pub schema_version: u32,
    pub scope: &'static str,
    pub verified: bool,
    pub status: &'static str,
    pub code: &'static str,
    pub remediation: &'static str,
    pub requested_sources: usize,
    pub sources: Vec<SourceVerification>,
    pub all_selected_schema_valid: Option<bool>,
    pub all_selected_snapshot_integrity_verified: Option<bool>,
    pub maximum_sources: usize,
    pub maximum_source_bytes: u64,
    pub maximum_total_bytes: u64,
    pub mutation_performed: bool,
    pub not_assessed: Vec<&'static str>,
}
/// A selected set is read under the existing shared lock, without Runtime or writes.
/// Errors withhold partial results. Matching receipts attest raw preservation only.
pub fn verify(root: &Path, active: bool, labels: &[String]) -> VerificationReport {
    let mut report = VerificationReport {
        schema_version: 1,
        scope: "owner_audit_verification",
        verified: false,
        status: "unavailable",
        code: "audit_evidence_unavailable",
        remediation: "Retain all evidence; inspect configuration, permissions and selected snapshot intents locally. Do not delete history or relax permissions.",
        requested_sources: labels.len().saturating_add(usize::from(active)),
        sources: Vec::new(),
        all_selected_schema_valid: None,
        all_selected_snapshot_integrity_verified: None,
        maximum_sources: MAX_EVIDENCE_SOURCES,
        maximum_source_bytes: MAX_LOG_BYTES,
        maximum_total_bytes: MAX_EVIDENCE_BYTES,
        mutation_performed: false,
        not_assessed: vec![
            "record_authenticity",
            "historical_completeness",
            "cross_source_chronology",
            "record_deduplication",
            "reset_completion",
            "unselected_evidence",
            "future_write_success",
            "power_loss_durability",
            "client_connectivity",
        ],
    };
    if OwnerStore::validate_selection(active, labels).is_err() {
        report.status = "invalid_request";
        report.code = "audit_evidence_selection_invalid";
        report.remediation = "Explicitly select 1 to 16 unique sources using --active and/or repeated --archive labels; labels use 1 to 32 lowercase ASCII letters, digits or hyphens.";
        return report;
    }
    let selected =
        OwnerStore::open(root, false).and_then(|mut store| store.selected(active, labels));
    let selected = match selected {
        Ok(selected) => selected,
        Err(error) => {
            (report.status, report.code) = match error.kind() {
                io::ErrorKind::NotFound => ("missing", "audit_evidence_missing"),
                io::ErrorKind::TimedOut => ("busy", "audit_evidence_busy"),
                io::ErrorKind::InvalidData => {
                    ("inspection_limit", "audit_evidence_inspection_limit")
                }
                _ => (
                    "insecure_or_unavailable",
                    "audit_evidence_security_integrity_or_io_failure",
                ),
            };
            return report;
        }
    };
    for (index, snapshot) in selected.into_iter().enumerate() {
        let is_active = active && index == 0;
        let (valid_records, invalid_records) = super::health::record_counts(&snapshot.bytes);
        report.sources.push(SourceVerification {
            ordinal: index + 1,
            kind: if is_active {
                "active"
            } else {
                "recovery_snapshot"
            },
            bytes: snapshot.bytes.len() as u64,
            valid_records,
            invalid_records,
            snapshot_integrity: if is_active { None } else { Some(true) },
        });
    }
    report.verified = report
        .sources
        .iter()
        .all(|source| source.invalid_records == 0);
    report.all_selected_schema_valid = Some(report.verified);
    report.all_selected_snapshot_integrity_verified =
        if labels.is_empty() { None } else { Some(true) };
    if report.verified {
        report.status = "verified";
        report.code = "audit_selected_evidence_verified";
        report.remediation = "Selected records match the metadata schema and selected snapshots match their local intents; authenticity, completeness, chronology and reset completion remain unassessed.";
    } else {
        report.status = "invalid_records";
        report.code = "audit_selected_records_invalid";
        report.remediation = "Retain private raw evidence. Matching snapshot intents preserve bytes but do not make corrupt metadata valid. Review health and any owner recovery separately; no repair was performed.";
    }
    report
}
