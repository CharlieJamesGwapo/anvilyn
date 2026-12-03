use serde_json::Value;
use std::{
    path::Path,
    process::{Command, Output},
};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}
fn finding<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["findings"]
        .as_array()
        .expect("structured findings")
        .iter()
        .find(|entry| entry["id"] == id)
        .expect("required finding")
}
#[test]
fn doctor_explains_real_initialization_and_preserves_success_fields() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[permissions]\ngit_inspect=false\n",
    )
    .unwrap();
    let original = std::fs::read(root.path().join("anvilyn.toml")).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["health"]["ready"], true);
    assert_eq!(report["configuration"], "valid");
    assert_eq!(report["policy"], "read_only");
    assert_eq!(report["audit"], "ready");
    assert_eq!(report["mcp_tools"], 9);
    assert_eq!(report["summary"]["status"], "PASS");
    assert_eq!(finding(&report, "audit_storage")["status"], "PASS");
    assert_eq!(finding(&report, "runtime_shutdown")["status"], "PASS");
    assert_eq!(finding(&report, "git_executable")["status"], "PASS");
    assert_eq!(
        std::fs::read(root.path().join("anvilyn.toml")).unwrap(),
        original
    );
    let audit = std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl")).unwrap();
    assert!(audit.contains("runtime_start") && audit.contains("runtime_stop"));
    assert!(
        report["not_assessed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "named_mcp_client_connectivity")
    );
}
#[test]
fn doctor_reports_invalid_config_without_echoing_input_or_initializing_audit() {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("private-token-fixture.toml");
    std::fs::write(&config, "secret-token-fixture = [").unwrap();
    let output = run(
        root.path(),
        &["--config", "private-token-fixture.toml", "doctor", "--json"],
    );
    assert_eq!(output.status.code(), Some(1));
    let report: Value =
        serde_json::from_slice(&output.stdout).expect("failed diagnosis is structured");
    assert_eq!(report["summary"]["status"], "FAIL");
    assert_eq!(report["health"]["ready"], false);
    assert_eq!(finding(&report, "configuration")["status"], "FAIL");
    assert_eq!(report["audit"], "not_checked");
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "configuration_error");
    for text in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(text);
        assert!(!text.contains("secret-token-fixture") && !text.contains("private-token-fixture"));
    }
    assert!(!root.path().join(".anvilyn").exists());
}
#[test]
fn doctor_does_not_grant_tools_when_the_allowlist_is_empty() {
    let root = tempfile::tempdir().unwrap();
    let text = "[permissions]\ncapabilities=[]\n";
    std::fs::write(root.path().join("anvilyn.toml"), text).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["mcp_tools"], 0);
    assert_eq!(report["summary"]["status"], "WARN");
    assert_eq!(finding(&report, "capabilities")["status"], "WARN");
    assert_eq!(
        std::fs::read_to_string(root.path().join("anvilyn.toml")).unwrap(),
        text
    );
}
#[test]
fn invalid_policy_stops_before_audit_and_explains_the_failure() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[filesystem]\nexcluded=[\"[\"]\n",
    )
    .unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "policy_integrity")["status"], "FAIL");
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn corrupt_audit_history_is_preserved_and_reported_without_echoing_it() {
    let root = tempfile::tempdir().unwrap();
    assert!(run(root.path(), &["--json", "doctor"]).status.success());
    let audit = root.path().join(".anvilyn/audit.jsonl");
    let original = b"private-token-fixture-not-json\n";
    std::fs::write(&audit, original).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "audit_storage")["status"], "FAIL");
    assert_eq!(report["health"]["ready"], false);
    assert_eq!(report["error"]["code"], "storage_error");
    assert_eq!(std::fs::read(audit).unwrap(), original);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-token-fixture"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private-token-fixture"));
}

#[test]
fn shutdown_audit_failure_cannot_report_ready_or_discard_existing_history() {
    let root = tempfile::tempdir().unwrap();
    assert!(run(root.path(), &["--json", "doctor"]).status.success());
    let audit = root.path().join(".anvilyn/audit.jsonl");
    const CAPACITY: usize = 16 * 1024 * 1024;
    // Leave room for startup, but not both required lifecycle records. Padding
    // is legal JSON whitespace and the metadata-only schema remains valid.
    let record = b"{\"timestamp_ms\":0,\"operation\":\"unknown\",\"outcome\":\"success\",\"duration_ms\":0}\n";
    let target = CAPACITY - 128;
    let mut original = record.repeat(target / record.len());
    original.pop();
    original.extend(std::iter::repeat_n(b' ', target % record.len()));
    original.push(b'\n');
    assert_eq!(original.len(), target);
    std::fs::write(&audit, &original).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "audit_storage")["status"], "PASS");
    assert_eq!(finding(&report, "runtime_shutdown")["status"], "FAIL");
    assert_eq!(report["summary"]["status"], "FAIL");
    assert_eq!(report["health"]["ready"], false);
    assert_eq!(report["audit"], "failed");
    assert_eq!(report["error"]["code"], "storage_error");
    let after = std::fs::read(audit).unwrap();
    assert!(after.starts_with(&original));
    assert!(after.len() > original.len() && after.len() <= CAPACITY);
    let appended = std::str::from_utf8(&after[original.len()..]).unwrap();
    assert!(appended.contains("runtime_start") && !appended.contains("runtime_stop"));
}

#[cfg(unix)]
#[test]
fn insecure_audit_mode_is_refused_without_permission_repair() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    assert!(run(root.path(), &["doctor"]).status.success());
    let path = root.path().join(".anvilyn/audit.jsonl");
    let original = std::fs::read(&path).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "audit_storage")["status"], "FAIL");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o644
    );
    assert_eq!(std::fs::read(path).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn git_candidate_discovery_does_not_execute_it_or_echo_environment_values() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let git = tools.path().join("git");
    let marker = tools.path().join("was-executed");
    std::fs::write(
        &git,
        "#!/bin/sh\nprintf ran > \"$ANVILYN_DOCTOR_GIT_MARKER\"\nexit 99\n",
    )
    .unwrap();
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o700)).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root.path())
        .args(["--json", "doctor"])
        .env("PATH", tools.path())
        .env("ANVILYN_DOCTOR_GIT_MARKER", &marker)
        .env("ANVILYN_PRIVATE_TOKEN", "sensitive-environment-fixture")
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["git_candidate"], "present");
    assert!(!marker.exists());
    for stream in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(stream);
        assert!(!text.contains("sensitive-environment-fixture"));
        assert!(!text.contains(tools.path().to_str().unwrap()));
    }
}

#[cfg(windows)]
#[test]
fn missing_optional_git_warns_without_failing_runtime_readiness() {
    let root = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root.path())
        .args(["--json", "doctor"])
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "git_executable")["status"], "WARN");
    assert_eq!(report["summary"]["status"], "WARN");
    assert_eq!(report["health"]["ready"], true);
}

#[cfg(unix)]
#[test]
fn symbolic_config_is_refused_before_audit_initialization() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("private-config.toml");
    std::fs::write(&target, "# private-token-fixture\n").unwrap();
    std::os::unix::fs::symlink(&target, root.path().join("anvilyn.toml")).unwrap();
    let output = run(root.path(), &["--json", "doctor"]);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(finding(&report, "configuration")["status"], "FAIL");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-token-fixture"));
    assert!(!root.path().join(".anvilyn").exists());
    assert_eq!(
        std::fs::read_to_string(target).unwrap(),
        "# private-token-fixture\n"
    );
}

#[test]
fn diagnostics_cannot_accept_escalated_or_unbounded_configuration() {
    for text in [
        "[permissions]\nfile_write=true\n".to_owned(),
        "[permissions]\nshell_execution=true\n".to_owned(),
        "[permissions]\nnetwork_access=true\n".to_owned(),
        "[permissions]\ngit_commit=true\n".to_owned(),
        "[approval]\nrequire_before_execute=false\n".to_owned(),
        "[filesystem]\nroot=\"../outside\"\n".to_owned(),
        "[limits]\nmax_depth=999\n".to_owned(),
        "#".repeat(65_537),
    ] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("anvilyn.toml");
        std::fs::write(&path, &text).unwrap();
        let output = run(root.path(), &["--json", "doctor"]);
        assert_eq!(output.status.code(), Some(1));
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(finding(&report, "configuration")["status"], "FAIL");
        assert_eq!(report["health"]["ready"], false);
        assert!(!root.path().join(".anvilyn").exists());
        assert_eq!(std::fs::read_to_string(path).unwrap(), text);
    }
}

#[test]
fn documented_offline_example_uses_real_diagnostics_without_changing_config() {
    let root = tempfile::tempdir().unwrap();
    let config = include_str!("../../../examples/doctor/anvilyn.toml");
    let path = root.path().join("anvilyn.toml");
    std::fs::write(&path, config).unwrap();
    let output = run(root.path(), &["doctor", "--json"]);
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["summary"]["status"], "PASS");
    assert_eq!(report["mcp_tools"], 2);
    assert_eq!(report["git_candidate"], "not_required");
    let inspection = run(root.path(), &["inspect", "--json"]);
    assert!(inspection.status.success());
    assert!(
        serde_json::from_slice::<Value>(&inspection.stdout)
            .unwrap()
            .is_object()
    );
    assert_eq!(std::fs::read_to_string(path).unwrap(), config);
}
