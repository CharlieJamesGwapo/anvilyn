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
fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[permissions]\ngit_inspect=false\n",
    )
    .unwrap();
    std::fs::write(
        root.path().join("source.txt"),
        "audit lifecycle\nplain context\n",
    )
    .unwrap();
    root
}
fn ok(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn make_plan(root: &Path) -> Output {
    run(
        root,
        &["--json", "context", "plan", "--task", "audit"],
        None,
    )
}
#[test]
fn plan_and_verify_are_real_audited_commands_and_legacy_context_keeps_its_shape() {
    let root = setup();
    let original = std::fs::read(root.path().join("source.txt")).unwrap();
    let cfg = std::fs::read(root.path().join("anvilyn.toml")).unwrap();
    let planned = make_plan(root.path());
    let value = ok(&planned);
    assert_eq!(value["scope"], "task_context_plan");
    assert_eq!(value["fragments"][0]["path"], "source.txt");
    let checked = ok(&run(
        root.path(),
        &["context", "verify", "-", "--json"],
        Some(&planned.stdout),
    ));
    assert_eq!(checked["all_fresh"], true);
    assert_eq!(checked["entries"][0]["status"], "fresh");
    assert!(!checked.to_string().contains("source.txt"));
    let legacy = ok(&run(root.path(), &["--json", "context"], None));
    assert!(legacy["project"].is_object());
    assert!(legacy["tree"].is_object());
    assert!(legacy.get("fragments").is_none());
    let audit = std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl")).unwrap();
    let rows: Vec<Value> = audit
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        rows.iter()
            .filter(|r| r["operation"] == "project_context" && r["outcome"] == "success")
            .count(),
        3
    );
    assert_eq!(
        rows.iter()
            .filter(|r| r["operation"] == "runtime_start")
            .count(),
        3
    );
    assert_eq!(
        rows.iter()
            .filter(|r| r["operation"] == "runtime_stop")
            .count(),
        3
    );
    assert!(
        !audit.contains("source.txt")
            && !audit.contains("audit lifecycle")
            && !audit.contains("--task")
    );
    assert_eq!(
        std::fs::read(root.path().join("source.txt")).unwrap(),
        original
    );
    assert_eq!(
        std::fs::read(root.path().join("anvilyn.toml")).unwrap(),
        cfg
    );
}
#[test]
fn edited_and_missing_sources_print_index_only_stale_reports_and_exit_one() {
    let root = setup();
    let planned = make_plan(root.path());
    ok(&planned);
    std::fs::write(root.path().join("receipt.json"), &planned.stdout).unwrap();
    std::fs::write(root.path().join("source.txt"), "changed view\n").unwrap();
    let out = run(
        root.path(),
        &["--json", "context", "verify", "receipt.json"],
        None,
    );
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["all_fresh"], false);
    assert_eq!(v["entries"][0]["status"], "changed");
    assert!(
        out.stderr.is_empty(),
        "completed mismatch is not invalid input: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("source.txt")).unwrap(),
        "changed view\n"
    );
    std::fs::rename(
        root.path().join("source.txt"),
        root.path().join("saved.txt"),
    )
    .unwrap();
    let out = run(
        root.path(),
        &["context", "verify", "-", "--json"],
        Some(&planned.stdout),
    );
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["entries"][0]["status"], "unavailable");
    assert!(!v.to_string().contains("source.txt"));
}
#[test]
fn new_modes_require_real_config_and_current_context_and_search_grants() {
    let empty = tempfile::tempdir().unwrap();
    let out = make_plan(empty.path());
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(!empty.path().join(".anvilyn").exists());
    let root = setup();
    let original = make_plan(root.path());
    ok(&original);
    for config in [
        "[permissions]\ncapabilities=['project_context']\n",
        "[permissions]\ncapabilities=['project_search']\n",
        "[permissions]\nfile_read=false\n",
    ] {
        std::fs::write(root.path().join("anvilyn.toml"), config).unwrap();
        for (args, input) in [
            (
                &[
                    "--json",
                    "context",
                    "plan",
                    "--task",
                    "private-input-canary",
                ][..],
                None,
            ),
            (
                &["--json", "context", "verify", "-"][..],
                Some(original.stdout.as_slice()),
            ),
        ] {
            let out = run(root.path(), args, input);
            assert_eq!(out.status.code(), Some(1));
            assert!(out.stdout.is_empty());
            let error: Value = serde_json::from_slice(&out.stderr).unwrap();
            assert_eq!(error["error"]["code"], "permission_denied");
            assert!(!String::from_utf8_lossy(&out.stderr).contains("private-input-canary"));
        }
    }
}
#[test]
fn malformed_and_oversized_receipts_and_tasks_do_not_echo_inputs() {
    let root = setup();
    for input in [
        b"{\"private-input-canary\":true}".to_vec(),
        vec![b'x'; 65537],
        b"[]".to_vec(),
    ] {
        let out = run(
            root.path(),
            &["--json", "context", "verify", "-"],
            Some(&input),
        );
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-input-canary"));
    }
    for task in ["private-input-canary\n", &"x".repeat(257)] {
        let out = run(
            root.path(),
            &["context", "plan", "--task", task, "--json"],
            None,
        );
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-input-canary"));
    }
    let log = std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl")).unwrap();
    assert!(!log.contains("private-input-canary"));
}
#[test]
fn blocked_receipt_paths_and_corrupt_audit_fail_closed_without_repair() {
    let root = setup();
    let receipt = make_plan(root.path());
    ok(&receipt);
    std::fs::write(root.path().join(".env"), &receipt.stdout).unwrap();
    for path in [
        "../receipt.json",
        ".env",
        r"C:\private-input-canary",
        "private-input-canary:stream",
    ] {
        let out = run(root.path(), &["--json", "context", "verify", path], None);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-input-canary"));
    }
    let file = root.path().join(".anvilyn/audit.jsonl");
    std::fs::write(&file, "private-input-canary\n").unwrap();
    let out = make_plan(root.path());
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["error"]["code"], "storage_error");
    assert_eq!(
        std::fs::read_to_string(file).unwrap(),
        "private-input-canary\n"
    );
}
#[test]
fn default_results_respect_owner_limits_and_input_file_limit_remains_enforced() {
    let root = setup();
    std::fs::write(
        root.path().join("anvilyn.toml"),
        "[permissions]\ngit_inspect=false\n[limits]\nmax_results=1\nmax_file_bytes=512\n",
    )
    .unwrap();
    std::fs::write(root.path().join("other.txt"), "audit\n").unwrap();
    let output = make_plan(root.path());
    let v = ok(&output);
    assert_eq!(v["fragments"].as_array().unwrap().len(), 1);
    assert_eq!(v["limits"]["max_files"], 1);
    std::fs::write(root.path().join("receipt.json"), &output.stdout).unwrap();
    assert!(output.stdout.len() > 512);
    assert!(
        !run(root.path(), &["context", "verify", "receipt.json"], None)
            .status
            .success()
    );
    assert_eq!(
        ok(&run(
            root.path(),
            &["context", "verify", "-", "--json"],
            Some(&output.stdout)
        ))["all_fresh"],
        true
    );
}
#[test]
fn real_selected_config_and_narrowed_root_work_outside_the_project_cwd() {
    let owner = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let project = owner.path().join("project ü with spaces");
    std::fs::create_dir(&project).unwrap();
    std::fs::write(project.join("data.txt"), "audit chosen-project\n").unwrap();
    std::fs::write(elsewhere.path().join("decoy.txt"), "audit decoy-project\n").unwrap();
    let cfg = owner.path().join("selected.toml");
    std::fs::write(
        &cfg,
        "[filesystem]\nroot='project ü with spaces'\n[permissions]\ngit_inspect=false\n",
    )
    .unwrap();
    let out = run(
        elsewhere.path(),
        &[
            "--config",
            cfg.to_str().unwrap(),
            "context",
            "plan",
            "--task",
            "audit",
            "--json",
        ],
        None,
    );
    let v = ok(&out);
    assert_eq!(v["fragments"][0]["path"], "data.txt");
    assert!(!v.to_string().contains("decoy-project"));
    assert_eq!(
        ok(&run(
            elsewhere.path(),
            &[
                "--config",
                cfg.to_str().unwrap(),
                "context",
                "verify",
                "-",
                "--json"
            ],
            Some(&out.stdout)
        ))["all_fresh"],
        true
    );
    assert!(!elsewhere.path().join(".anvilyn").exists());
    assert!(!owner.path().join(".anvilyn").exists());
}
#[test]
fn receipt_text_never_enters_verification_output_or_audit() {
    let root = setup();
    let output = make_plan(root.path());
    let mut receipt = ok(&output);
    receipt["fragments"][0]["text"] = json!("private-input-canary");
    let out = run(
        root.path(),
        &["--json", "context", "verify", "-"],
        Some(&serde_json::to_vec(&receipt).unwrap()),
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    for bytes in [&out.stdout, &out.stderr] {
        assert!(!String::from_utf8_lossy(bytes).contains("private-input-canary"));
    }
    assert!(
        !std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl"))
            .unwrap()
            .contains("private-input-canary")
    );
}
