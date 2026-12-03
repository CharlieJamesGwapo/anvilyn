"""Independent verification of privacy-bounded owner CLI summaries for native fixtures."""
import json
import release

NOT_ASSESSED = ["record_authenticity", "historical_completeness", "cross_source_chronology", "record_deduplication", "reset_completion", "unselected_evidence", "future_write_success", "power_loss_durability", "client_connectivity"]
RETAIN = "Retain all evidence; inspect configuration, permissions and selected snapshot intents locally. Do not delete history or relax permissions."
FINDINGS = {
    "verified": ("audit_selected_evidence_verified", "Selected records match the metadata schema and selected snapshots match their local intents; authenticity, completeness, chronology and reset completion remain unassessed."),
    "invalid_records": ("audit_selected_records_invalid", "Retain private raw evidence. Matching snapshot intents preserve bytes but do not make corrupt metadata valid. Review health and any owner recovery separately; no repair was performed."),
    "invalid_request": ("audit_evidence_selection_invalid", "Explicitly select 1 to 16 unique sources using --active and/or repeated --archive labels; labels use 1 to 32 lowercase ASCII letters, digits or hyphens."),
    "missing": ("audit_evidence_missing", RETAIN),
    "busy": ("audit_evidence_busy", RETAIN),
    "inspection_limit": ("audit_evidence_inspection_limit", RETAIN),
    "insecure_or_unavailable": ("audit_evidence_security_integrity_or_io_failure", RETAIN),
}


def require_report(raw, expected_sources, status="verified", requested=None):
    def unique(pairs):
        value = {}
        for key, item in pairs:
            if key in value:
                raise ValueError("duplicate")
            value[key] = item
        return value
    def invalid(_):
        raise ValueError("number")
    try:
        value = json.loads(raw, object_pairs_hook=unique, parse_constant=invalid)
        inspected = status in ["verified", "invalid_records"]
        expected = {"schema_version":1, "scope":"owner_audit_verification", "verified":status == "verified", "status":status,
                    "code":FINDINGS[status][0], "remediation":FINDINGS[status][1],
                    "requested_sources":len(expected_sources) if requested is None else requested, "sources":expected_sources,
                    "all_selected_schema_valid":status == "verified" if inspected else None,
                    "all_selected_snapshot_integrity_verified":True if inspected and any(s["kind"] == "recovery_snapshot" for s in expected_sources) else None,
                    "maximum_sources":16, "maximum_source_bytes":16*1024*1024, "maximum_total_bytes":32*1024*1024,
                    "mutation_performed":False, "not_assessed":NOT_ASSESSED}
        # JSON equality alone would accept bools in integer fields. Canonical serialized
        # equality retains exact JSON types, all fixed fields and the absence of raw data.
        if json.dumps(value, sort_keys=True) != json.dumps(expected, sort_keys=True):
            raise ValueError("summary mismatch")
    except (ValueError, TypeError, KeyError, UnicodeError):
        raise release.ReleaseError("execution_failed", "Selected audit verification evidence differs from its exact private summary") from None
    return value
