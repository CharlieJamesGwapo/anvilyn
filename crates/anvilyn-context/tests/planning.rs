use anvilyn_context::{PlanRequest, decode_plan, plan, verify};
use anvilyn_core::Config;
use anvilyn_policy::Policy;
use serde_json::{Value, json};
use std::fs;

fn policy(root: &std::path::Path) -> Policy {
    Policy::new(&Config::default_at(root).unwrap()).unwrap()
}
fn request(task: &str) -> PlanRequest {
    PlanRequest {
        task: task.into(),
        max_bytes: 16_384,
        max_files: 8,
    }
}
fn value<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn ranks_literal_path_and_content_matches_and_preserves_real_line_ranges() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(
        root.path().join("src/audit.rs"),
        "// heading\naudit lifecycle\nnext line\n",
    )
    .unwrap();
    fs::write(root.path().join("notes.txt"), "audit\n").unwrap();
    fs::write(root.path().join("unrelated.txt"), "unrelated\n").unwrap();
    let p = policy(root.path());
    let result = plan(&p, &request("help me understand audit lifecycle")).unwrap();
    let v = value(&result);
    assert_eq!(v["fragments"][0]["path"], "src/audit.rs");
    assert_eq!(v["fragments"][0]["line_start"], 2);
    assert_eq!(v["fragments"][0]["line_end"], 3);
    assert_eq!(v["fragments"][0]["text"], "audit lifecycle\nnext line");
    assert_eq!(v["fragments"][0]["score"], 6);
    assert_eq!(v["fragments"][1]["text"], "audit");
    assert_eq!(
        v["fragments"][1]["excerpt_sha256"],
        "b81f37a043a6f767e7c94d105f4bd31282f3ecc20680bb9d09bd93461cf4c863"
    );
    assert_eq!(v["stats"]["unmatched_files"], 1);
    assert!(!v.to_string().contains("help me understand"));
    let roundtrip = decode_plan(&serde_json::to_vec_pretty(&result).unwrap()).unwrap();
    assert!(verify(&p, &roundtrip).unwrap().all_fresh);
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn excludes_sensitive_content_before_matching_and_hashing_even_with_control_characters() {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("audit.rs"),
        "audit\napi_\0key=private-canary-one\nlast safe line\n",
    )
    .unwrap();
    fs::write(root.path().join(".env"), "private-canary-one\n").unwrap();
    let p = policy(root.path());
    let receipt = plan(&p, &request("audit")).unwrap();
    let v = value(&receipt);
    assert_eq!(v["fragments"][0]["text"], "audit");
    assert_eq!(v["fragments"][0]["line_end"], 1);
    assert!(!v.to_string().contains("private-canary-one"));
    assert!(!v.to_string().contains(".env"));
    assert_eq!(v["stats"]["redacted_lines"], 1);
    assert!(
        plan(&p, &request("private-canary-one"))
            .unwrap()
            .fragments
            .is_empty()
    );
    fs::write(
        root.path().join("audit.rs"),
        "audit\r\napi_key=private-canary-two\r\nlast safe line\r\n",
    )
    .unwrap();
    assert!(
        verify(&p, &receipt).unwrap().all_fresh,
        "canonical view intentionally ignores hidden-value/line-ending changes"
    );
}

#[test]
fn clips_utf8_and_respects_result_and_text_budgets_with_stable_observed_ties() {
    let root = tempfile::tempdir().unwrap();
    for name in ["b.txt", "a.txt"] {
        fs::write(root.path().join(name), "é audit matching\nsecond\n").unwrap();
    }
    let p = policy(root.path());
    let mut req = request("audit");
    req.max_bytes = 3;
    req.max_files = 1;
    let result = plan(&p, &req).unwrap();
    let v = value(&result);
    assert_eq!(v["fragments"][0]["path"], "a.txt");
    assert_eq!(v["fragments"][0]["text"], "é ");
    assert_eq!(v["fragments"][0]["end_line_truncated"], true);
    assert!(result.stats.selected_bytes <= 3);
    assert!(verify(&p, &result).unwrap().all_fresh);
    assert_eq!(
        serde_json::to_vec(&result).unwrap(),
        serde_json::to_vec(&plan(&p, &req).unwrap()).unwrap()
    );
    req.max_bytes = 1;
    assert!(plan(&p, &req).unwrap().fragments.is_empty());
}

#[test]
fn path_only_matches_take_shareable_context_without_claiming_content_matches() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("audit.rs"), "\nplain source\nnext\n").unwrap();
    let result = value(&plan(&policy(root.path()), &request("audit")).unwrap());
    assert_eq!(result["fragments"][0]["line_start"], 2);
    assert_eq!(result["fragments"][0]["score"], 4);
    assert_eq!(result["fragments"][0]["reasons"], json!(["path_match"]));
}

#[test]
fn context_and_search_grants_and_file_read_are_all_required() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("data.txt"), "audit\n").unwrap();
    let original = plan(&policy(root.path()), &request("audit")).unwrap();
    for revoked in ["project_context", "project_search", "file_read"] {
        let mut cfg = Config::default_at(root.path()).unwrap();
        if revoked == "file_read" {
            cfg.permissions.file_read = false;
        } else {
            cfg.permissions.capabilities.retain(|v| v != revoked);
        }
        let p = Policy::new(&cfg).unwrap();
        assert!(plan(&p, &request("audit")).is_err());
        assert!(verify(&p, &original).is_err());
    }
}

#[test]
fn invalid_tasks_and_limits_fail_instead_of_expanding_budgets() {
    let root = tempfile::tempdir().unwrap();
    let p = policy(root.path());
    for task in [
        "",
        "help me understand",
        "audit\nimplementation",
        &"x".repeat(257),
        &"x".repeat(65),
        "aa bb cc dd ee ff gg hh ii jj kk ll mm nn oo pp qq",
    ] {
        assert!(plan(&p, &request(task)).is_err(), "{task:?}");
    }
    for (bytes, files) in [(0, 1), (32769, 1), (1, 0), (1, 33)] {
        let mut r = request("audit");
        r.max_bytes = bytes;
        r.max_files = files;
        assert!(plan(&p, &r).is_err());
    }
    let mut cfg = Config::default_at(root.path()).unwrap();
    cfg.limits.max_results = 1;
    assert!(plan(&Policy::new(&cfg).unwrap(), &request("audit")).is_err());
}

#[test]
fn receipts_report_changed_unavailable_and_reject_wrong_root_or_tampered_text() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    fs::write(root.path().join("data.txt"), "audit\nsafe\n").unwrap();
    let p = policy(root.path());
    let original = plan(&p, &request("audit")).unwrap();
    assert!(verify(&p, &original).unwrap().all_fresh);
    fs::write(root.path().join("data.txt"), "audit\nchanged\n").unwrap();
    let changed = value(&verify(&p, &original).unwrap());
    assert_eq!(changed["entries"][0]["status"], "changed");
    fs::rename(root.path().join("data.txt"), root.path().join("saved.txt")).unwrap();
    let missing = value(&verify(&p, &original).unwrap());
    assert_eq!(missing["entries"][0]["status"], "unavailable");
    assert!(!missing.to_string().contains("data.txt"));
    assert!(verify(&policy(other.path()), &original).is_err());
    let mut altered = original.clone();
    altered.fragments[0].text = "private-input-canary".into();
    assert!(verify(&p, &altered).is_err());
}

#[test]
fn current_exclusions_and_depth_limits_are_reapplied_to_receipts() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(root.path().join("src/audit.rs"), "audit\n").unwrap();
    let original = plan(&policy(root.path()), &request("audit")).unwrap();
    for depth in [false, true] {
        let mut cfg = Config::default_at(root.path()).unwrap();
        if depth {
            cfg.limits.max_depth = 1;
        } else {
            cfg.filesystem.excluded = vec!["src/*".into()];
        }
        let p = Policy::new(&cfg).unwrap();
        assert_eq!(
            value(&verify(&p, &original).unwrap())["entries"][0]["status"],
            "unavailable"
        );
    }
}

#[test]
fn receipt_decoder_is_bounded_and_rejects_duplicate_unknown_and_array_objects() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "audit\n").unwrap();
    let report = plan(&policy(root.path()), &request("audit")).unwrap();
    let v = value(&report);
    let good = serde_json::to_vec(&report).unwrap();
    assert!(decode_plan(&good).is_ok());
    let mut unknown = v.clone();
    unknown["extra"] = json!("private-input-canary");
    assert!(decode_plan(&serde_json::to_vec(&unknown).unwrap()).is_err());
    let text = String::from_utf8(good).unwrap();
    let duplicate = text.replacen('{', "{\"schema_version\":1,", 1);
    assert!(decode_plan(duplicate.as_bytes()).is_err());
    for field in ["stats", "limits"] {
        let mut bad = v.clone();
        bad[field] = json!([]);
        assert!(decode_plan(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad = v.clone();
    bad["fragments"][0] = json!([]);
    assert!(decode_plan(&serde_json::to_vec(&bad).unwrap()).is_err());
    assert!(decode_plan(&vec![b' '; 65537]).is_err());
    assert!(decode_plan(b"[]").is_err());
    assert!(decode_plan(format!("{text} true").as_bytes()).is_err());
    let mut bad = v.clone();
    bad["fragments"][0]["line_start"] = json!(0);
    assert!(
        verify(
            &policy(root.path()),
            &decode_plan(&serde_json::to_vec(&bad).unwrap()).unwrap()
        )
        .is_err()
    );
}

#[test]
fn physical_entry_and_scan_byte_limits_are_explicit_without_disclosing_excluded_names() {
    let root = tempfile::tempdir().unwrap();
    for n in 0..10 {
        fs::write(root.path().join(format!(".env-{n}")), "private").unwrap();
    }
    let mut cfg = Config::default_at(root.path()).unwrap();
    cfg.limits.max_entries = 3;
    let report = value(&plan(&Policy::new(&cfg).unwrap(), &request("audit")).unwrap());
    assert_eq!(report["stats"]["directory_entries_examined"], 4);
    assert!(
        report["limits_hit"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "entries")
    );
    assert!(!report.to_string().contains(".env-"));
    let root = tempfile::tempdir().unwrap();
    let text = format!("audit{}", "x".repeat(1_048_576 - 5));
    for n in 0..5 {
        fs::write(root.path().join(format!("{n}.txt")), &text).unwrap();
    }
    let mut cfg = Config::default_at(root.path()).unwrap();
    cfg.limits.max_file_bytes = 1_048_576;
    let report = plan(&Policy::new(&cfg).unwrap(), &request("audit")).unwrap();
    assert_eq!(report.stats.source_bytes_read, 4 * 1_048_576);
    assert_eq!(report.stats.files_considered, 4);
    assert!(
        value(&report)["limits_hit"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "scan_bytes")
    );
}

#[test]
fn binary_and_oversized_sources_are_unavailable_and_do_not_enter_receipts() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("binary.txt"), b"audit\xff").unwrap();
    fs::write(root.path().join("large.txt"), "audit".repeat(100)).unwrap();
    let mut cfg = Config::default_at(root.path()).unwrap();
    cfg.limits.max_file_bytes = 64;
    let r = plan(&Policy::new(&cfg).unwrap(), &request("audit")).unwrap();
    assert!(r.fragments.is_empty());
    assert_eq!(r.stats.unavailable_files, 2);
    assert!(verify(&Policy::new(&cfg).unwrap(), &r).is_err());
}

#[test]
fn long_paths_cannot_exceed_the_complete_json_report_bound() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().canonicalize().unwrap();
    let mut path = base.clone();
    for _ in 0..5 {
        path = path.join("a".repeat(160));
        fs::create_dir(&path).unwrap();
    }
    for n in 0..32 {
        fs::write(
            path.join(format!("audit-{n:02}.txt")),
            format!("audit{}", "x".repeat(1100)),
        )
        .unwrap();
    }
    let mut cfg = Config::default_at(&base).unwrap();
    cfg.limits.max_depth = 8;
    let mut r = request("audit");
    r.max_files = 32;
    r.max_bytes = 32768;
    let p = Policy::new(&cfg).unwrap();
    let report = plan(&p, &r).unwrap();
    let bytes = serde_json::to_vec_pretty(&report).unwrap();
    assert!(bytes.len() <= 65536);
    assert!(
        value(&report)["limits_hit"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "report_bytes")
    );
    assert!(report.fragments.len() < 32);
    assert!(verify(&p, &decode_plan(&bytes).unwrap()).unwrap().all_fresh);
}

#[cfg(unix)]
#[test]
fn source_symlinks_are_never_followed_during_planning_or_verification() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(root.path().join("audit.txt"), "audit\n").unwrap();
    fs::write(
        outside.path().join("private.txt"),
        "audit private-outside-canary\n",
    )
    .unwrap();
    let p = policy(root.path());
    let receipt = plan(&p, &request("audit")).unwrap();
    fs::rename(root.path().join("audit.txt"), root.path().join("saved.txt")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("private.txt"),
        root.path().join("audit.txt"),
    )
    .unwrap();
    assert_eq!(
        value(&verify(&p, &receipt).unwrap())["entries"][0]["status"],
        "unavailable"
    );
    assert!(
        !value(&plan(&p, &request("audit")).unwrap())
            .to_string()
            .contains("private-outside-canary")
    );
}

#[test]
fn file_scan_budget_stops_before_an_unexamined_matching_file() {
    let root = tempfile::tempdir().unwrap();
    for n in 0..256 {
        fs::write(root.path().join(format!("a-{n:03}.txt")), "").unwrap();
    }
    fs::write(root.path().join("z-needle.txt"), "needle\n").unwrap();
    let report = plan(&policy(root.path()), &request("needle")).unwrap();
    assert_eq!(report.stats.files_considered, 256);
    assert!(report.fragments.is_empty());
    assert!(
        value(&report)["limits_hit"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "scan_files")
    );
}

#[test]
fn non_exact_scan_exhaustion_reports_why_a_larger_matching_source_was_unread() {
    let root = tempfile::tempdir().unwrap();
    for n in 0..3 {
        fs::write(
            root.path().join(format!("a-{n}.txt")),
            "a".repeat(1_048_576),
        )
        .unwrap();
    }
    fs::write(root.path().join("b.txt"), "b".repeat(768 * 1024)).unwrap();
    fs::write(
        root.path().join("z-match.txt"),
        format!("needle{}", "c".repeat(512 * 1024 - 6)),
    )
    .unwrap();
    let mut cfg = Config::default_at(root.path()).unwrap();
    cfg.limits.max_file_bytes = 1_048_576;
    let report = plan(&Policy::new(&cfg).unwrap(), &request("needle")).unwrap();
    assert!(report.fragments.is_empty());
    assert_eq!(report.stats.source_bytes_read, 3 * 1_048_576 + 768 * 1024);
    assert!(
        value(&report)["limits_hit"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "scan_bytes")
    );
    assert!(!value(&report).to_string().contains("z-match.txt"));
}
#[test]
fn inconsistent_numeric_receipt_counters_cannot_claim_freshness() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "audit\n").unwrap();
    let p = policy(root.path());
    let original = plan(&p, &request("audit")).unwrap();
    for field in [
        "unavailable_files",
        "matching_files",
        "files_considered",
        "redacted_lines",
        "directory_entries_examined",
    ] {
        let mut bad = value(&original);
        bad["stats"][field] = json!(if field == "directory_entries_examined" {
            original.limits.max_entries + 2
        } else {
            1_000_000
        });
        let decoded = decode_plan(&serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(verify(&p, &decoded).is_err(), "{field}");
    }
}
