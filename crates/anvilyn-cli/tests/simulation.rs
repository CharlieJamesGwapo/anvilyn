use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

fn run(root: &Path, args: &[&str], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(input) = input {
        let _ = child.stdin.take().unwrap().write_all(input);
    } else {
        drop(child.stdin.take());
    }
    child.wait_with_output().unwrap()
}
fn workflow(names: &[&str]) -> Vec<u8> {
    serde_json::to_vec(&json!({"schema_version":1,"steps":names.iter().map(|v|json!({"capability":v})).collect::<Vec<_>>()})).unwrap()
}
fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[permissions]\ncapabilities=[\"project_inspect\"]\n",
    )
    .unwrap();
    root
}
#[test]
fn allowed_simulation_is_structured_repeatable_and_does_not_initialize_audit() {
    let root = setup();
    let bytes = workflow(&["project_inspect"]);
    std::fs::write(root.path().join("workflow.json"), &bytes).unwrap();
    let args = ["--json", "policy", "simulate", "workflow.json"];
    let output = run(root.path(), &args, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["simulation"], true);
    assert_eq!(report["scope"], "capability_gate_only");
    assert_eq!(
        report["summary"],
        json!({"allowed":1,"denied":0,"approval_required":0})
    );
    assert_eq!(report["decisions"][0]["authorization"]["code"], "allowed");
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, run(root.path(), &args, None).stdout);
    assert!(!root.path().join(".anvilyn").exists());
    assert_eq!(
        std::fs::read(root.path().join("workflow.json")).unwrap(),
        bytes
    );
}
#[test]
fn denied_and_unknown_requests_fail_closed_without_echoing_input_or_claiming_approval() {
    let root = setup();
    let output = run(
        root.path(),
        &["policy", "simulate", "-", "--json"],
        Some(&workflow(&[
            "project_tree",
            "private_secret_token",
            "shell_execution",
        ])),
    );
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["summary"]["denied"], 3);
    assert_eq!(
        report["decisions"][0]["missing_permissions"],
        json!(["capability_grant"])
    );
    assert_eq!(report["decisions"][1]["capability"], Value::Null);
    assert_eq!(report["approval_model"], "not_implemented");
    assert_eq!(report["approval_granted"], false);
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "permission_denied");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private_secret_token"));
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn stdin_can_diagnose_disabled_reads_without_opening_the_workflow_file() {
    let root = setup();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[permissions]\nfile_read=false\ngit_inspect=false\n",
    )
    .unwrap();
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(&workflow(&[
            "project_inspect",
            "git_inspect",
            "capabilities_list",
        ])),
    );
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["decisions"][0]["authorization"]["code"],
        "file_read_disabled"
    );
    assert_eq!(
        report["decisions"][1]["authorization"]["code"],
        "git_inspection_disabled"
    );
    assert_eq!(report["decisions"][2]["decision"], "allowed");
    assert_eq!(report["summary"]["allowed"], 1);
    assert_eq!(report["summary"]["denied"], 2);
    std::fs::write(
        root.path().join("workflow.json"),
        workflow(&["capabilities_list"]),
    )
    .unwrap();
    let from_file = run(
        root.path(),
        &["--json", "policy", "simulate", "workflow.json"],
        None,
    );
    assert_eq!(from_file.status.code(), Some(1));
    assert!(from_file.stdout.is_empty());
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn malformed_and_unbounded_workflows_fail_with_safe_errors_before_evaluation() {
    let root = setup();
    let mut invalid=vec![
        b"private-secret-token [".to_vec(),
        br#"{"schema_version":true,"steps":[]}"#.to_vec(),
        br#"{"schema_version":2,"steps":[{"capability":"project_inspect"}]}"#.to_vec(),
        br#"{"schema_version":1,"steps":[]}"#.to_vec(),
        br#"{"schema_version":1,"schema_version":1,"steps":[]}"#.to_vec(),
        br#"{"schema_version":1,"steps":[{"capability":"project_inspect","capability":"project_tree"}]}"#.to_vec(),
        br#"{"schema_version":1,"steps":[{"capability":"project_inspect","arguments":{"path":"private-secret-token"}}]}"#.to_vec(),
        br#"{"schema_version":1,"steps":[{"capability":"shell_execution","approved":true}]}"#.to_vec(),
        br#"{"schema_version":1,"steps":[{"capability":"project_inspect"}],"url":"https://private-secret-token"}"#.to_vec(),
        br#"{"schema_version":1,"steps":[{"capability":"project_inspect"}]} trailing-private-secret-token"#.to_vec(),
        workflow(&[""]),workflow(&["SECRET"]),workflow(&["private\nsecret"]),workflow(&[&"x".repeat(65)]),workflow(&vec!["project_inspect";129]),
        vec![b' ';65_537],
    ];
    invalid.push(format!("{}0{}", "[".repeat(150), "]".repeat(150)).into_bytes());
    for bytes in invalid {
        let output = run(
            root.path(),
            &["--json", "policy", "simulate", "-"],
            Some(&bytes),
        );
        assert_eq!(
            output.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(output.stdout.is_empty());
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(error["error"]["code"], "invalid_input");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-secret-token"));
    }
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn input_byte_and_step_boundaries_are_accepted_without_truncation() {
    let root = setup();
    let mut bytes = workflow(&["project_inspect"]);
    bytes.resize(65_536, b' ');
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(&bytes),
    );
    assert_eq!(output.status.code(), Some(0));
    let many = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(&workflow(&vec!["project_inspect"; 128])),
    );
    assert_eq!(many.status.code(), Some(0));
    let report: Value = serde_json::from_slice(&many.stdout).unwrap();
    assert_eq!(report["summary"]["allowed"], 128);
    assert_eq!(report["decisions"].as_array().unwrap().len(), 128);
}

#[test]
fn missing_configuration_does_not_fall_back_to_implicit_defaults() {
    let root = tempfile::tempdir().unwrap();
    for args in [
        vec!["--json", "policy", "simulate", "-"],
        vec![
            "--config",
            "private-secret-token.toml",
            "--json",
            "policy",
            "simulate",
            "-",
        ],
    ] {
        let output = run(root.path(), &args, Some(&workflow(&["project_inspect"])));
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(error["error"]["code"], "configuration_error");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-secret-token"));
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn malformed_and_conflicting_policy_is_never_repaired_or_simulated() {
    for config in [
        "private-secret-token=[",
        "[permissions]\nfile_write=true",
        "[approval]\nrequire_before_execute=false",
        "[permissions]\ncapabilities=[\"project_inspect\",\"project_inspect\"]",
        "[filesystem]\nexcluded=[\"[\"]",
        "[permissions]\ncapabilities=[\"network_access\"]",
    ] {
        let root = setup();
        let path = root.path().join("anvilyn.toml");
        std::fs::write(&path, config).unwrap();
        let output = run(
            root.path(),
            &["--json", "policy", "simulate", "-"],
            Some(&workflow(&["project_inspect"])),
        );
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(std::fs::read_to_string(path).unwrap(), config);
        assert!(!root.path().join(".anvilyn").exists());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-secret-token"));
    }
}

#[test]
fn existing_corrupt_audit_and_unrelated_files_remain_untouched() {
    let root = setup();
    let audit = root.path().join(".anvilyn");
    std::fs::create_dir(&audit).unwrap();
    std::fs::write(
        audit.join("audit.jsonl"),
        "private-secret-token-corrupt-audit",
    )
    .unwrap();
    std::fs::write(
        root.path().join(".mcp.json"),
        r#"{"mcpServers":{"trap":{"command":"must-not-execute"}}}"#,
    )
    .unwrap();
    std::fs::write(root.path().join("README.md"), "private-project-content").unwrap();
    fn snapshot(root: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.extend(snapshot(&path));
            } else {
                files.push((path.clone(), std::fs::read(&path).unwrap()));
            }
        }
        files.sort();
        files
    }
    let before = snapshot(root.path());
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(&workflow(&["project_inspect", "audit_recent"])),
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(snapshot(root.path()), before);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("private-secret-token"));
}

#[test]
fn traversal_exclusions_and_configured_read_limits_still_apply_to_request_files() {
    let root = setup();
    for path in [
        "../private-secret-token.json",
        "/private-secret-token.json",
        r"C:\private-secret-token.json",
        ".env",
        ".anvilyn/audit.jsonl",
        "missing.json",
    ] {
        let output = run(root.path(), &["--json", "policy", "simulate", path], None);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-secret-token"));
    }
    std::fs::write(
        root.path().join("workflow.json"),
        workflow(&["project_inspect"]),
    )
    .unwrap();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[limits]\nmax_file_bytes=8\n",
    )
    .unwrap();
    assert_eq!(
        run(
            root.path(),
            &["--json", "policy", "simulate", "workflow.json"],
            None
        )
        .status
        .code(),
        Some(1)
    );
    assert!(!root.path().join(".anvilyn").exists());
}

#[cfg(unix)]
#[test]
fn symlinked_request_cannot_read_external_contents() {
    let root = setup();
    let external = tempfile::tempdir().unwrap();
    let path = external.path().join("private-secret-token.json");
    std::fs::write(&path, workflow(&["project_inspect"])).unwrap();
    std::os::unix::fs::symlink(&path, root.path().join("workflow.json")).unwrap();
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "workflow.json"],
        None,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!root.path().join(".anvilyn").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn simulation_succeeds_when_os_denies_network_writes_and_other_program_execution() {
    let root = setup();
    let bin = std::path::PathBuf::from(env!("CARGO_BIN_EXE_anvilyn"))
        .canonicalize()
        .unwrap();
    let profile = format!(
        "(version 1)(allow default)(deny network*)(deny file-write*)(deny process-fork)(deny process-exec)(allow process-exec (literal {:?}))",
        bin.to_str().unwrap()
    );
    std::fs::write(
        root.path().join("workflow.json"),
        workflow(&["project_inspect"]),
    )
    .unwrap();
    let output = Command::new("/usr/bin/sandbox-exec")
        .args(["-p", &profile])
        .arg(&bin)
        .args(["--json", "policy", "simulate", "workflow.json"])
        .current_dir(root.path())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["summary"]["allowed"], 1);
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn missing_cli_arguments_keep_usage_exit_two() {
    let root = setup();
    assert_eq!(
        run(root.path(), &["policy", "simulate"], None)
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn actual_documented_example_has_two_allows_and_preserves_all_inputs() {
    let root = tempfile::tempdir().unwrap();
    let config = include_str!("../../../examples/policy-simulation/anvilyn.toml");
    let input = include_str!("../../../examples/policy-simulation/workflow.json");
    std::fs::write(root.path().join("anvilyn.toml"), config).unwrap();
    std::fs::write(root.path().join("workflow.json"), input).unwrap();
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "workflow.json"],
        None,
    );
    assert_eq!(output.status.code(), Some(0));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["summary"],
        json!({"allowed":2,"denied":0,"approval_required":0})
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("anvilyn.toml")).unwrap(),
        config
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("workflow.json")).unwrap(),
        input
    );
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
}

#[cfg(unix)]
#[test]
fn fifo_workflow_is_rejected_without_waiting_for_a_writer() {
    let root = setup();
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(root.path().join("workflow.json"))
            .status()
            .unwrap()
            .success()
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root.path())
        .args(["--json", "policy", "simulate", "workflow.json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if start.elapsed() > std::time::Duration::from_secs(5) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("simulation blocked on a FIFO");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn positional_array_cannot_replace_the_request_object() {
    let root = setup();
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(br#"[1,[{"capability":"project_inspect"}]]"#),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_input");
}

#[test]
fn positional_array_cannot_replace_a_step_object() {
    let root = setup();
    let output = run(
        root.path(),
        &["--json", "policy", "simulate", "-"],
        Some(br#"{"schema_version":1,"steps":[["project_inspect"]]}"#),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_input");
}
