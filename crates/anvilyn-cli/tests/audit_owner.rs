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
fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|_| {
        panic!(
            "stdout={} stderr={}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    })
}
#[test]
fn missing_health_does_not_create_audit_and_legacy_still_initializes() {
    let d = setup();
    let o = run(d.path(), &["--json", "audit", "health"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(json(&o)["status"], "missing");
    assert!(o.stderr.is_empty());
    assert!(!d.path().join(".anvilyn").exists());
    assert!(run(d.path(), &["audit", "--limit", "1"]).status.success());
    let before = fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap();
    let h = run(d.path(), &["audit", "health", "--json"]);
    assert!(h.status.success());
    assert_eq!(json(&h)["status"], "healthy");
    assert_eq!(
        fs::read(d.path().join(".anvilyn/audit.jsonl")).unwrap(),
        before
    );
}
#[test]
fn corrupt_health_explicit_recovery_archive_check_and_runtime_resume() {
    let d = setup();
    assert!(run(d.path(), &["audit"]).status.success());
    let active = d.path().join(".anvilyn/audit.jsonl");
    let raw = b"PRIVATE_AUDIT_CANARY\xff{partial";
    fs::write(&active, raw).unwrap();
    let h = run(d.path(), &["audit", "health", "--json"]);
    assert_eq!(h.status.code(), Some(1));
    let health = json(&h);
    assert!(!String::from_utf8_lossy(&h.stdout).contains("PRIVATE_AUDIT_CANARY"));
    let sha = health["sha256"].as_str().unwrap();
    for extra in [vec![], vec!["--allow-write"]] {
        let mut args = vec![
            "--json",
            "audit",
            "recover",
            "--archive",
            "manual",
            "--expect-sha256",
            if extra.is_empty() {
                sha
            } else {
                "0000000000000000000000000000000000000000000000000000000000000000"
            },
        ];
        args.extend(extra);
        assert_eq!(run(d.path(), &args).status.code(), Some(1));
        assert_eq!(fs::read(&active).unwrap(), raw);
    }
    let o = run(
        d.path(),
        &[
            "--json",
            "audit",
            "recover",
            "--archive",
            "manual",
            "--expect-sha256",
            sha,
            "--allow-write",
        ],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(json(&o)["active_reset_recorded"], true);
    assert_eq!(
        fs::read(d.path().join(".anvilyn/recovery-manual.jsonl")).unwrap(),
        raw
    );
    let h = run(
        d.path(),
        &["audit", "health", "--archive", "manual", "--json"],
    );
    assert!(h.status.success());
    assert_eq!(json(&h)["status"], "preserved_snapshot");
    assert_eq!(json(&h)["invalid_records"], 1);
    assert!(run(d.path(), &["audit"]).status.success());
    assert!(run(d.path(), &["doctor", "--json"]).status.success());
    assert_eq!(
        fs::read(d.path().join(".anvilyn/recovery-manual.jsonl")).unwrap(),
        raw
    );
}
#[test]
fn config_grants_and_unsafe_inputs_cannot_bypass_owner_boundary() {
    let d = setup();
    assert!(run(d.path(), &["audit"]).status.success());
    let active = d.path().join(".anvilyn/audit.jsonl");
    let before = fs::read(&active).unwrap();
    let cfg = fs::read(d.path().join("anvilyn.toml")).unwrap();
    fs::write(
        d.path().join("anvilyn.toml"),
        "[permissions]\ncapabilities=[]\n",
    )
    .unwrap();
    let o = run(d.path(), &["--json", "audit", "health"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert_eq!(fs::read(&active).unwrap(), before);
    fs::write(d.path().join("anvilyn.toml"), cfg).unwrap();
    let hash = json(&run(d.path(), &["--json", "audit", "health"]))["sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    let o = run(
        d.path(),
        &[
            "--json",
            "audit",
            "recover",
            "--archive",
            "../PRIVATE_ARG",
            "--expect-sha256",
            &hash,
            "--allow-write",
        ],
    );
    assert_eq!(o.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&o.stderr).contains("PRIVATE_ARG"));
    assert_eq!(fs::read(&active).unwrap(), before);
    let d = tempfile::tempdir().unwrap();
    assert_eq!(run(d.path(), &["audit", "health"]).status.code(), Some(1));
    assert!(!d.path().join(".anvilyn").exists());
}
#[test]
fn hyphenated_owner_values_are_validated_without_echoing_private_input() {
    let d = setup();
    assert!(run(d.path(), &["audit"]).status.success());
    let bad = run(
        d.path(),
        &[
            "--json",
            "audit",
            "health",
            "--archive",
            "--PRIVATE_LABEL_EXAMPLE",
        ],
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&bad.stderr).contains("PRIVATE_LABEL_EXAMPLE"));
    let sha = json(&run(d.path(), &["--json", "audit", "health"]))["sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    let recovered = run(
        d.path(),
        &[
            "--json",
            "audit",
            "recover",
            "--archive",
            "-case",
            "--expect-sha256",
            &sha,
            "--allow-write",
        ],
    );
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    let bad = run(
        d.path(),
        &[
            "--json",
            "audit",
            "recover",
            "--archive",
            "next",
            "--expect-sha256",
            "--PRIVATE_HASH",
            "--allow-write",
        ],
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&bad.stderr).contains("PRIVATE_HASH"));
}
