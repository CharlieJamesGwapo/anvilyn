use serde_json::Value;
use std::{
    fs,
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
fn setup() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("anvilyn.toml"),
        "[permissions]\ngit_inspect=false\n",
    )
    .unwrap();
    d
}
fn value(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)))
}
#[test]
fn verify_requires_explicit_selection_and_never_creates_missing_storage() {
    let d = setup();
    for (args, status) in [
        (vec!["audit", "verify", "--json"], "invalid_request"),
        (vec!["audit", "verify", "--active", "--json"], "missing"),
    ] {
        let out = run(d.path(), &args);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(value(&out)["status"], status);
        assert!(out.stderr.is_empty());
        assert!(!d.path().join(".anvilyn").exists());
    }
}
#[test]
fn actual_cli_verifies_selected_history_without_raw_identifiers_or_mutation() {
    let d = setup();
    assert!(run(d.path(), &["audit"]).status.success());
    let digest = value(&run(d.path(), &["audit", "health", "--json"]))["sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        run(
            d.path(),
            &[
                "audit",
                "recover",
                "--archive",
                "private-label",
                "--expect-sha256",
                &digest,
                "--allow-write"
            ]
        )
        .status
        .success()
    );
    let before = fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap();
    let cfg = fs::read(d.path().join("anvilyn.toml")).unwrap();
    let out = run(
        d.path(),
        &[
            "audit",
            "verify",
            "--active",
            "--archive",
            "private-label",
            "--json",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    let v = value(&out);
    assert_eq!(v["scope"], "owner_audit_verification");
    assert_eq!(v["verified"], true);
    assert_eq!(v["sources"].as_array().unwrap().len(), 2);
    for secret in [
        "private-label",
        &digest,
        d.path().to_str().unwrap(),
        "timestamp_ms",
        "runtime_start",
    ] {
        assert!(!String::from_utf8_lossy(&out.stdout).contains(secret));
    }
    assert_eq!(
        fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap(),
        before
    );
    assert_eq!(fs::read(d.path().join("anvilyn.toml")).unwrap(), cfg);
    assert_eq!(fs::read_dir(d.path().join(".anvilyn")).unwrap().count(), 3);
}
#[test]
fn invalid_selection_and_permission_denials_do_not_echo_or_grant_access() {
    let d = setup();
    for label in ["../PRIVATE_ARG", "--PRIVATE_ARG", "C:\\PRIVATE_ARG", "a:b"] {
        let out = run(d.path(), &["audit", "verify", "--archive", label, "--json"]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(value(&out)["status"], "invalid_request");
        assert!(out.stderr.is_empty());
        assert!(!String::from_utf8_lossy(&out.stdout).contains("PRIVATE_ARG"));
    }
    let duplicate = run(
        d.path(),
        &[
            "audit",
            "verify",
            "--archive",
            "same",
            "--archive",
            "same",
            "--json",
        ],
    );
    assert_eq!(value(&duplicate)["status"], "invalid_request");
    fs::write(
        d.path().join("anvilyn.toml"),
        "[permissions]\ncapabilities=[]\n",
    )
    .unwrap();
    let out = run(d.path(), &["audit", "verify", "--active", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stderr).unwrap()["error"]["code"],
        "permission_denied"
    );
    assert!(!d.path().join(".anvilyn").exists());
}
#[cfg(target_os = "macos")]
#[test]
fn offline_verification_runs_with_os_denial_of_network_writes_and_other_programs() {
    let d = setup();
    assert!(run(d.path(), &["audit"]).status.success());
    let before = fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_anvilyn"))
        .canonicalize()
        .unwrap();
    let profile = format!(
        "(version 1)(allow default)(deny network*)(deny file-write*)(deny process-fork)(deny process-exec)(allow process-exec (literal {:?}))",
        bin.to_str().unwrap()
    );
    let out = Command::new("/usr/bin/sandbox-exec")
        .args(["-p", &profile])
        .arg(bin)
        .args(["audit", "verify", "--active", "--json"])
        .current_dir(d.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    assert_eq!(value(&out)["verified"], true);
    assert_eq!(
        fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap(),
        before
    );
}
