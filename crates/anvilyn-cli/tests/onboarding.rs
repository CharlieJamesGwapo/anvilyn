use serde_json::{Value, json};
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
fn success(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn config(root: &Path, text: &str) {
    std::fs::write(root.join("anvilyn.toml"), text).unwrap();
}

#[test]
fn previews_serialize_six_native_schemas_without_changing_project_or_settings() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project ü with spaces");
    std::fs::create_dir(&root).unwrap();
    config(&root, "[permissions]\ngit_inspect=false\n");
    std::fs::write(root.join(".mcp.json"), "existing unrelated settings\n").unwrap();
    for client in [
        "codex",
        "claude-code",
        "cursor",
        "gemini-cli",
        "opencode-v1",
        "opencode-v2",
    ] {
        let v = success(&run(&root, &["--json", "client", "preview", client]));
        assert_eq!(v["schema_version"], 1);
        assert_eq!(v["client"], client);
        assert_eq!(v["preview_only"], true);
        assert_eq!(v["client_executed"], false);
        let parsed: Value = if client == "codex" {
            let t: toml::Value = toml::from_str(v["snippet"].as_str().unwrap()).unwrap();
            serde_json::to_value(t).unwrap()
        } else {
            serde_json::from_str(v["snippet"].as_str().unwrap()).unwrap()
        };
        assert_eq!(parsed, v["configuration"]);
        let entry = match client {
            "codex" => &parsed["mcp_servers"]["anvilyn"],
            "opencode-v1" => &parsed["mcp"]["anvilyn"],
            "opencode-v2" => &parsed["mcp"]["servers"]["anvilyn"],
            _ => &parsed["mcpServers"]["anvilyn"],
        };
        let (executable, args) = if client.starts_with("opencode-") {
            (
                entry["command"][0].as_str().unwrap(),
                entry["command"].as_array().unwrap()[1..].to_vec(),
            )
        } else {
            (
                entry["command"].as_str().unwrap(),
                entry["args"].as_array().unwrap().clone(),
            )
        };
        assert_eq!(
            Path::new(executable).canonicalize().unwrap(),
            Path::new(env!("CARGO_BIN_EXE_anvilyn"))
                .canonicalize()
                .unwrap()
        );
        assert_eq!(
            args,
            json!([
                "--config",
                root.canonicalize().unwrap().join("anvilyn.toml"),
                "mcp"
            ])
            .as_array()
            .unwrap()
            .clone()
        );
        if client == "gemini-cli" {
            assert_eq!(entry["trust"], false);
        }
        assert_eq!(
            std::fs::read_to_string(root.join(".mcp.json")).unwrap(),
            "existing unrelated settings\n"
        );
        assert!(!root.join(".anvilyn").exists());
    }
    assert_eq!(
        std::fs::read_to_string(root.join("anvilyn.toml")).unwrap(),
        "[permissions]\ngit_inspect=false\n"
    );
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
}

#[test]
fn preview_requires_a_real_configuration_even_when_runtime_defaults_would_work() {
    let root = tempfile::tempdir().unwrap();
    let out = run(root.path(), &["--json", "client", "preview", "codex"]);
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "configuration_error");
    assert!(out.stdout.is_empty());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn preview_rejects_bad_config_policy_and_unknown_client_without_echo_or_audit() {
    let root = tempfile::tempdir().unwrap();
    for (text, client, expected) in [
        ("private-token-fixture = [", "codex", "configuration_error"),
        (
            "[filesystem]\nexcluded=[\"[\"]\n",
            "codex",
            "configuration_error",
        ),
        (
            "[permissions]\nfile_write=true\n",
            "codex",
            "configuration_error",
        ),
        ("", "private-token-fixture", "invalid_input"),
    ] {
        config(root.path(), text);
        let out = run(root.path(), &["--json", "client", "preview", client]);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let error: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(error["error"]["code"], expected);
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-token-fixture"));
        assert!(!root.path().join(".anvilyn").exists());
        assert_eq!(
            std::fs::read_to_string(root.path().join("anvilyn.toml")).unwrap(),
            text
        );
    }
}

#[test]
fn preview_uses_explicit_configuration_outside_cwd_and_preserves_existing_audit() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    config(root.path(), "[permissions]\ngit_inspect=false\n");
    success(&run(root.path(), &["--json", "doctor"]));
    let audit = root.path().join(".anvilyn/audit.jsonl");
    let before = std::fs::read(&audit).unwrap();
    let path = root.path().join("anvilyn.toml");
    let v = success(&run(
        other.path(),
        &[
            "--json",
            "--config",
            path.to_str().unwrap(),
            "client",
            "preview",
            "claude-code",
        ],
    ));
    assert_eq!(
        v["configuration"]["mcpServers"]["anvilyn"]["args"][1],
        json!(root.path().canonicalize().unwrap().join("anvilyn.toml"))
    );
    assert_eq!(std::fs::read(audit).unwrap(), before);
    assert_eq!(std::fs::read_dir(other.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn preview_rejects_linked_config_control_and_non_utf8_paths_without_writing() {
    use std::{
        ffi::OsString,
        os::unix::{ffi::OsStringExt, fs::symlink},
    };
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("real.toml");
    std::fs::write(&real, "").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(temp.path())
        .args(["--json", "--config"])
        .arg(OsString::from_vec(b"non-utf8-\xff.toml".to_vec()))
        .args(["client", "preview", "codex"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_input");
    assert!(!temp.path().join(".anvilyn").exists());
    symlink(&real, temp.path().join("anvilyn.toml")).unwrap();
    let out = run(temp.path(), &["--json", "client", "preview", "codex"]);
    assert_eq!(out.status.code(), Some(1));
    {
        let name = OsString::from("private-token-fixture\nfolder");
        let root = temp.path().join(name);
        std::fs::create_dir(&root).unwrap();
        config(&root, "");
        let out = run(&root, &["--json", "client", "preview", "codex"]);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-token-fixture"));
        assert!(!root.join(".anvilyn").exists());
    }
}

#[test]
fn onboard_combines_real_readiness_decisions_and_config_bound_next_steps() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    config(root.path(), "[permissions]\ngit_inspect=false\n");
    let path = root.path().join("anvilyn.toml");
    let report = success(&run(
        elsewhere.path(),
        &["--json", "--config", path.to_str().unwrap(), "onboard"],
    ));
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["scope"], "guided_local_project_readiness");
    assert_eq!(report["summary"]["status"], "PASS");
    assert_eq!(report["diagnostics"]["mcp_tools"], 9);
    let decisions = report["diagnostics"]["capability_decisions"]
        .as_array()
        .unwrap();
    assert_eq!(decisions.len(), 10);
    assert_eq!(
        decisions
            .iter()
            .filter(|d| d["authorization"]["allowed"] == true)
            .count(),
        9
    );
    let denied = decisions
        .iter()
        .find(|d| d["operation"] == "git_inspect")
        .unwrap();
    assert_eq!(denied["authorization"]["code"], "git_inspection_disabled");
    let steps = report["next_steps"].as_array().unwrap();
    let preview = steps.iter().find(|s| s["id"] == "preview_client").unwrap();
    assert_eq!(
        preview["command"],
        json!([
            env!("CARGO_BIN_EXE_anvilyn"),
            "--config",
            root.path().canonicalize().unwrap().join("anvilyn.toml"),
            "client",
            "preview",
            "codex"
        ])
    );
    for step in steps {
        assert!(!step["action"].as_str().unwrap().is_empty());
    }
    assert_eq!(report["client_connectivity"], "not_assessed");
    assert_eq!(report["automatic_changes"], false);
    assert_eq!(report["audit_lifecycle_records"], true);
    assert_eq!(std::fs::read_dir(elsewhere.path()).unwrap().count(), 0);
    let log = std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl")).unwrap();
    assert!(log.contains("runtime_start") && log.contains("runtime_stop"));
    assert!(!log.contains("project_inspect"));
}

#[test]
fn onboard_keeps_empty_grants_as_warning_and_does_not_suggest_enabling_them() {
    let root = tempfile::tempdir().unwrap();
    let text = "[permissions]\ncapabilities=[]\n";
    config(root.path(), text);
    let report = success(&run(root.path(), &["onboard", "--json"]));
    assert_eq!(report["summary"]["status"], "WARN");
    assert_eq!(report["diagnostics"]["mcp_tools"], 0);
    assert!(
        report["diagnostics"]["capability_decisions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["authorization"]["allowed"] == false)
    );
    assert!(
        report["next_steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "review_findings")
    );
    assert!(
        !report["next_steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "inspect_project")
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("anvilyn.toml")).unwrap(),
        text
    );
}

#[test]
fn onboard_reports_missing_invalid_configuration_and_policy_without_audit_or_echo() {
    for text in [
        None,
        Some("private-token-fixture = ["),
        Some("[filesystem]\nexcluded=[\"[\"]\n"),
    ] {
        let root = tempfile::tempdir().unwrap();
        if let Some(text) = text {
            config(root.path(), text);
        }
        let out = run(root.path(), &["onboard", "--json"]);
        assert_eq!(out.status.code(), Some(1));
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["summary"]["status"], "FAIL");
        assert_eq!(report["diagnostics"]["capability_decisions"], Value::Null);
        assert_eq!(report["next_steps"].as_array().unwrap().len(), 1);
        assert_eq!(report["next_steps"][0]["id"], "review_findings");
        assert!(!root.path().join(".anvilyn").exists());
        for bytes in [&out.stdout, &out.stderr] {
            assert!(!String::from_utf8_lossy(bytes).contains("private-token-fixture"));
        }
    }
}

#[test]
fn onboard_preserves_corrupt_audit_and_cannot_produce_healthy_next_steps() {
    let root = tempfile::tempdir().unwrap();
    config(root.path(), "[permissions]\ngit_inspect=false\n");
    success(&run(root.path(), &["--json", "doctor"]));
    let audit = root.path().join(".anvilyn/audit.jsonl");
    let original = "private-token-fixture\n";
    std::fs::write(&audit, original).unwrap();
    let out = run(root.path(), &["onboard", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["summary"]["status"], "FAIL");
    assert_eq!(report["diagnostics"]["error"]["code"], "storage_error");
    assert_eq!(report["next_steps"][0]["id"], "review_findings");
    assert_eq!(report["next_steps"].as_array().unwrap().len(), 1);
    assert_eq!(std::fs::read_to_string(audit).unwrap(), original);
    for bytes in [&out.stdout, &out.stderr] {
        assert!(!String::from_utf8_lossy(bytes).contains("private-token-fixture"));
    }
}

#[test]
fn failed_onboard_cannot_claim_persisted_lifecycle_records() {
    let root = tempfile::tempdir().unwrap();
    let out = run(root.path(), &["onboard", "--json"]);
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["audit_lifecycle_records"], false);
    assert_eq!(report["diagnostics"]["runtime_lifecycle"], "not_started");
    assert!(!root.path().join(".anvilyn").exists());
}

#[cfg(unix)]
#[test]
fn previews_roundtrip_quote_and_backslash_paths_without_shell_interpolation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("quotes'\"back\\slash $literal");
    std::fs::create_dir(&root).unwrap();
    config(&root, "");
    for client in ["codex", "claude-code"] {
        let value = success(&run(&root, &["client", "preview", client, "--json"]));
        let parsed: Value = if client == "codex" {
            serde_json::to_value(
                toml::from_str::<toml::Value>(value["snippet"].as_str().unwrap()).unwrap(),
            )
            .unwrap()
        } else {
            serde_json::from_str(value["snippet"].as_str().unwrap()).unwrap()
        };
        let entry = if client == "codex" {
            &parsed["mcp_servers"]["anvilyn"]
        } else {
            &parsed["mcpServers"]["anvilyn"]
        };
        assert_eq!(
            entry["args"][1],
            json!(root.canonicalize().unwrap().join("anvilyn.toml"))
        );
        assert!(!root.join(".anvilyn").exists());
    }
}

#[test]
fn onboard_audit_suggestion_respects_the_selected_result_budget() {
    let root = tempfile::tempdir().unwrap();
    config(
        root.path(),
        "[permissions]\ngit_inspect=false\n[limits]\nmax_results=1\n",
    );
    let report = success(&run(root.path(), &["onboard", "--json"]));
    let args = report["next_steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "review_audit")
        .unwrap()["command"]
        .as_array()
        .unwrap();
    let output = Command::new(args[0].as_str().unwrap())
        .args(args[1..].iter().map(|v| v.as_str().unwrap()))
        .current_dir(root.path())
        .output()
        .unwrap();
    let audit = success(&output);
    assert_eq!(audit["records"].as_array().unwrap().len(), 1);
}

#[test]
fn preview_rejects_client_interpolation_in_config_and_executable_paths() {
    let root = tempfile::tempdir().unwrap();
    for (client, name) in [
        ("claude-code", "${ANVILYN_LITERAL}.toml"),
        ("gemini-cli", "$ANVILYN_LITERAL.toml"),
        ("cursor", "${env:ANVILYN_LITERAL}.toml"),
    ] {
        // ':' is not a legal Windows filename; the general ${...} case is still exercised there.
        let name = if cfg!(windows) && client == "cursor" {
            "${ANVILYN_LITERAL}.toml"
        } else {
            name
        };
        std::fs::write(root.path().join(name), "").unwrap();
        let out = run(
            root.path(),
            &["--json", "--config", name, "client", "preview", client],
        );
        assert_eq!(out.status.code(), Some(1), "{client}");
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("ANVILYN_LITERAL"));
        assert!(!root.path().join(".anvilyn").exists());
    }
    config(root.path(), "");
    let binary = root.path().join("anvilyn-${ANVILYN_LITERAL}.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_anvilyn"), &binary).unwrap();
    let out = Command::new(&binary)
        .current_dir(root.path())
        .args(["client", "preview", "claude-code", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("ANVILYN_LITERAL"));
    assert!(!root.path().join(".anvilyn").exists());
}

#[cfg(unix)]
#[test]
fn opencode_preview_refuses_env_and_file_interpolation_but_keeps_literal_dollars() {
    let root = tempfile::tempdir().unwrap();
    for client in ["opencode-v1", "opencode-v2"] {
        for name in ["{env:ANVILYN_LITERAL}.toml", "{file:ANVILYN_LITERAL}.toml"] {
            std::fs::write(root.path().join(name), "").unwrap();
            let out = run(
                root.path(),
                &["--json", "--config", name, "client", "preview", client],
            );
            assert_eq!(out.status.code(), Some(1));
            assert!(out.stdout.is_empty());
            assert!(!String::from_utf8_lossy(&out.stderr).contains("ANVILYN_LITERAL"));
        }
    }
    std::fs::write(root.path().join("$ANVILYN_LITERAL.toml"), "").unwrap();
    for client in ["codex", "claude-code", "opencode-v1", "opencode-v2"] {
        let value = success(&run(
            root.path(),
            &[
                "--json",
                "--config",
                "$ANVILYN_LITERAL.toml",
                "client",
                "preview",
                client,
            ],
        ));
        assert!(
            value["snippet"]
                .as_str()
                .unwrap()
                .contains("$ANVILYN_LITERAL.toml")
        );
    }
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn emitted_steps_use_the_narrowed_project_from_a_foreign_working_directory() {
    let owner = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let project = owner.path().join("project");
    std::fs::create_dir(&project).unwrap();
    std::fs::write(
        project.join("package.json"),
        r#"{"name":"narrowed-real-project"}"#,
    )
    .unwrap();
    std::fs::write(
        elsewhere.path().join("package.json"),
        r#"{"name":"wrong-decoy-project"}"#,
    )
    .unwrap();
    let selected = owner.path().join("selected.toml");
    let original =
        "[filesystem]\nroot='project'\n[permissions]\ngit_inspect=false\n[limits]\nmax_results=1\n";
    std::fs::write(&selected, original).unwrap();
    let report = success(&run(
        elsewhere.path(),
        &["--config", selected.to_str().unwrap(), "onboard", "--json"],
    ));
    for id in ["inspect_project", "review_audit", "preview_client"] {
        let args = report["next_steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|step| step["id"] == id)
            .unwrap()["command"]
            .as_array()
            .unwrap();
        let out = Command::new(args[0].as_str().unwrap())
            .args(args[1..].iter().map(|v| v.as_str().unwrap()))
            .current_dir(elsewhere.path())
            .output()
            .unwrap();
        let value = success(&out);
        if id == "inspect_project" {
            assert_eq!(
                value["manifests"][0]["package_name"],
                "narrowed-real-project"
            );
            assert_eq!(
                Path::new(value["root"].as_str().unwrap()),
                project.canonicalize().unwrap()
            );
            assert!(!value.to_string().contains("wrong-decoy-project"));
        } else if id == "review_audit" {
            assert_eq!(value["records"].as_array().unwrap().len(), 1);
        }
    }
    assert!(!elsewhere.path().join(".anvilyn").exists());
    assert!(!owner.path().join(".anvilyn").exists());
    assert!(project.join(".anvilyn").is_dir());
    assert_eq!(std::fs::read_to_string(selected).unwrap(), original);
}
