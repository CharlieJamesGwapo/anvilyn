use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
fn run(root: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn cli_help_version_and_init_never_overwrites() {
    let d = tempfile::tempdir().unwrap();
    let h = run(d.path(), &["--help"]);
    assert!(h.status.success());
    assert!(String::from_utf8(h.stdout).unwrap().contains("Local"));
    assert!(
        String::from_utf8(run(d.path(), &["--version"]).stdout)
            .unwrap()
            .contains("0.1.0")
    );
    assert!(run(d.path(), &["init"]).status.success());
    let path = d.path().join("anvilyn.toml");
    let original = std::fs::read(&path).unwrap();
    assert!(!run(d.path(), &["init"]).status.success());
    assert_eq!(std::fs::read(path).unwrap(), original);
    for args in [
        &["--json", "doctor"][..],
        &["status"],
        &["inspect"],
        &["context"],
        &["skills", "list"],
        &["skills", "validate"],
        &["audit"],
        &["config", "show"],
    ] {
        let output = run(d.path(), args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap();
    }
}
#[test]
fn invalid_configuration_fails_without_echoing_values() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("bad.toml"),
        "[permissions]\nfile_write=true\n",
    )
    .unwrap();
    let out = run(d.path(), &["--config", "bad.toml", "inspect"]);
    assert!(!out.status.success());
    std::fs::write(d.path().join("bad.toml"), "token-secret-not-real = [").unwrap();
    let out = run(d.path(), &["--json", "--config", "bad.toml", "inspect"]);
    assert!(!out.status.success());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("token-secret"));
    assert!(serde_json::from_slice::<Value>(&out.stderr).unwrap()["error"]["code"].is_string());
    assert!(
        !run(d.path(), &["--config", "missing.toml", "inspect"])
            .status
            .success()
    );
}
struct Client {
    child: Child,
    input: Option<ChildStdin>,
    rx: mpsc::Receiver<Value>,
    id: u64,
}
impl Client {
    fn new(root: &std::path::Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
            .args(["--verbose", "mcp"])
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let stderr = child.stderr.take().unwrap();
        let (ready_tx, ready_rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if line.contains("MCP runtime ready") {
                    let _ = ready_tx.send(());
                }
            }
        });
        ready_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("runtime announces readiness on stderr");
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                let v =
                    serde_json::from_str(&line).expect("stdout contains only JSON protocol frames");
                if tx.send(v).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            rx,
            id: 0,
        }
    }
    fn send(&mut self, v: Value) {
        writeln!(self.input.as_mut().unwrap(), "{v}").unwrap();
        self.input.as_mut().unwrap().flush().unwrap();
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let id = self.id;
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        loop {
            let v = self
                .rx
                .recv_timeout(Duration::from_secs(10))
                .expect("protocol response within timeout");
            if v["id"] == id {
                return v;
            }
        }
    }
    fn initialize(&mut self) {
        let v=self.request("initialize",json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"anvilyn-test","version":"1"}}));
        assert!(v["result"]["capabilities"]["tools"].is_object(), "{v}");
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    }
    fn eof(&mut self) {
        self.input.take();
        let start = Instant::now();
        loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                assert!(s.success());
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "server must exit after EOF"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.input.take();
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}
#[test]
fn real_stdio_initialization_tools_resources_prompts_and_eof() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(d.path().join(".env"), "TOKEN=not-a-real-secret\n").unwrap();
    let mut c = Client::new(d.path());
    c.initialize();
    let v = c.request("tools/list", json!({}));
    assert_eq!(v["result"]["tools"].as_array().unwrap().len(), 10, "{v}");
    let v = c.request(
        "tools/call",
        json!({"name":"project_inspect","arguments":{}}),
    );
    assert_eq!(v["result"]["isError"], false, "{v}");
    let v = c.request(
        "tools/call",
        json!({"name":"project_search","arguments":{"query":3}}),
    );
    assert_eq!(v["result"]["isError"], true, "{v}");
    let v = c.request(
        "tools/call",
        json!({"name":"project_tree","arguments":{"path":"../"}}),
    );
    assert_eq!(v["result"]["isError"], true, "{v}");
    let v = c.request(
        "tools/call",
        json!({"name":"project_search","arguments":{"query":"TOKEN"}}),
    );
    assert!(!v.to_string().contains("not-a-real-secret"));
    let v = c.request("tools/call", json!({"name":"unknown","arguments":{}}));
    assert_eq!(v["error"]["code"], -32601);
    let v = c.request("resources/list", json!({}));
    assert_eq!(
        v["result"]["resources"][0]["uri"],
        "anvilyn://project/context"
    );
    let v = c.request("resources/read", json!({"uri":"anvilyn://project/context"}));
    assert!(v["result"]["contents"].is_array(), "{v}");
    let v = c.request("prompts/list", json!({}));
    assert_eq!(v["result"]["prompts"][0]["name"], "project_review");
    let v = c.request("prompts/get", json!({"name":"project_review"}));
    assert!(v["result"]["messages"].is_array(), "{v}");
    c.eof();
    let log = std::fs::read_to_string(d.path().join(".anvilyn/audit.jsonl")).unwrap();
    assert!(log.contains("runtime_stop"));
    assert!(!log.contains("TOKEN"));
    assert!(!log.contains("not-a-real-secret"));
}
#[test]
fn current_protocol_supports_request_metadata_without_legacy_handshake() {
    let d = tempfile::tempdir().unwrap();
    let mut c = Client::new(d.path());
    let v=c.request("tools/list",json!({"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"anvilyn-test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}));
    assert!(v["result"]["tools"].is_array(), "{v}");
    c.eof();
}
#[cfg(unix)]
#[test]
fn termination_signal_before_mcp_handshake_does_not_hang() {
    let d = tempfile::tempdir().unwrap();
    let mut c = Client::new(d.path());
    assert!(
        Command::new("kill")
            .args(["-TERM", &c.child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let start = Instant::now();
    loop {
        if let Some(s) = c.child.try_wait().unwrap() {
            assert!(s.success());
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn oversized_and_malformed_frames_do_not_corrupt_following_requests() {
    let d = tempfile::tempdir().unwrap();
    let mut c = Client::new(d.path());
    c.initialize();
    c.send(json!({"jsonrpc":"2.0","id":999,"method":"tools/call","params":{"name":"project_search","arguments":{"query":"x".repeat(70_000)}}}));
    writeln!(
        c.input.as_mut().unwrap(),
        "{{invalid-json-not-a-real-secret"
    )
    .unwrap();
    c.input.as_mut().unwrap().flush().unwrap();
    let v = c.request("tools/list", json!({}));
    assert!(v["result"]["tools"].is_array(), "{v}");
    c.eof();
    let log = std::fs::read_to_string(d.path().join(".anvilyn/audit.jsonl")).unwrap();
    assert!(!log.contains("invalid-json-not-a-real-secret"));
}

#[test]
fn cli_local_install_requires_opt_in_and_never_executes_scripts() {
    let project = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let skill = source.path().join("review");
    std::fs::create_dir(&skill).unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: review\ndescription: Review source safely\n---\nNever execute scripts.\n",
    )
    .unwrap();
    std::fs::write(skill.join("script.sh"), "exit 73\n").unwrap();
    let source = skill.to_str().unwrap();
    assert!(
        !run(project.path(), &["skills", "install", source])
            .status
            .success()
    );
    assert!(!project.path().join("skills/review").exists());
    let out = run(
        project.path(),
        &["skills", "install", source, "--allow-write"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(project.path().join("skills/review/SKILL.md").is_file());
    assert!(
        run(project.path(), &["skills", "inspect", "review"])
            .status
            .success()
    );
    assert!(run(project.path(), &["skills", "updates"]).status.success());
    assert!(
        !run(
            project.path(),
            &["skills", "install", source, "--allow-write"]
        )
        .status
        .success()
    );
}

#[cfg(unix)]
#[test]
fn project_local_git_is_never_selected_from_path() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    assert!(
        Command::new("/usr/bin/git")
            .arg("init")
            .arg("--quiet")
            .arg(d.path())
            .status()
            .unwrap()
            .success()
    );
    let fake = d.path().join("git");
    std::fs::write(&fake, "#!/bin/sh\ntouch untrusted-git-executed\nexit 1\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_anvilyn"))
        .current_dir(d.path())
        .env("PATH", ".:/usr/bin:/bin")
        .args(["--json", "context"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!d.path().join("untrusted-git-executed").exists());
}
#[cfg(unix)]
#[test]
fn interrupt_after_initialization_shuts_down_with_open_stdin() {
    let d = tempfile::tempdir().unwrap();
    let mut c = Client::new(d.path());
    c.initialize();
    assert!(
        Command::new("kill")
            .args(["-INT", &c.child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let start = Instant::now();
    loop {
        if let Some(s) = c.child.try_wait().unwrap() {
            assert!(s.success());
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(7));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        std::fs::read_to_string(d.path().join(".anvilyn/audit.jsonl"))
            .unwrap()
            .contains("runtime_stop")
    );
}

#[test]
fn cli_detects_new_local_source_without_modifying_installed_skill() {
    let project = tempfile::tempdir().unwrap();
    let parent = tempfile::tempdir().unwrap();
    let source = parent.path().join("review");
    std::fs::create_dir(&source).unwrap();
    let original = "---\nname: review\ndescription: Review source safely\n---\nVersion one.\n";
    std::fs::write(source.join("SKILL.md"), original).unwrap();
    assert!(
        run(
            project.path(),
            &[
                "skills",
                "install",
                source.to_str().unwrap(),
                "--allow-write"
            ]
        )
        .status
        .success()
    );
    std::fs::write(
        source.join("SKILL.md"),
        original.replace("Version one", "Version two"),
    )
    .unwrap();
    let out = run(
        project.path(),
        &[
            "--json",
            "skills",
            "updates",
            "--source",
            source.to_str().unwrap(),
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["update_available"], true);
    assert_eq!(
        std::fs::read_to_string(project.path().join("skills/review/SKILL.md")).unwrap(),
        original
    );
}

#[test]
fn security_inspector_and_explainer_are_read_only_and_policy_derived() {
    let root = tempfile::tempdir().unwrap();
    assert!(run(root.path(), &["init"]).status.success());
    let path = root.path().join("anvilyn.toml");
    let initial = std::fs::read(&path).unwrap();
    let out = run(root.path(), &["--json", "security", "inspect"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["tools"].as_array().unwrap().len(), 10);
    assert_eq!(value["scope"], "configured_capability_policy");
    assert_eq!(value["mcp_file_write"], false);
    assert_eq!(value["mcp_network"], false);
    for tool in value["tools"].as_array().unwrap() {
        assert_eq!(tool["authorization"]["allowed"], true);
    }
    let out = run(
        root.path(),
        &["--json", "security", "explain", "project_inspect"],
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["authorization"]["code"], "allowed");
    let config = String::from_utf8(initial.clone())
        .unwrap()
        .replace("file_read = true", "file_read = false");
    std::fs::write(&path, &config).unwrap();
    let out = run(root.path(), &["security", "explain", "project_inspect"]);
    assert!(out.status.success());
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["authorization"]["code"], "file_read_disabled");
    assert_eq!(value["authorization"]["allowed"], false);
    assert_eq!(std::fs::read_to_string(path).unwrap(), config);
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn security_explainer_denies_unknown_without_echoing_sensitive_input() {
    let root = tempfile::tempdir().unwrap();
    let out = run(
        root.path(),
        &[
            "--json",
            "security",
            "explain",
            "untrusted-secret-operation",
        ],
    );
    assert!(out.status.success());
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["authorization"]["code"], "unknown_capability");
    assert!(value["operation"].is_null());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("untrusted-secret-operation"));
    assert!(!root.path().join(".anvilyn").exists());
    std::fs::write(
        root.path().join("bad.toml"),
        "[permissions]\nfile_write = true",
    )
    .unwrap();
    let out = run(
        root.path(),
        &["--config", "bad.toml", "--json", "security", "inspect"],
    );
    assert!(!out.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stderr).unwrap()["error"]["code"],
        "configuration_error"
    );
}

#[test]
fn security_tutorial_configuration_matches_documented_decisions() {
    let root = tempfile::tempdir().unwrap();
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/security-inspector/anvilyn.toml")
        .canonicalize()
        .unwrap();
    for (operation, expected) in [
        ("project_inspect", "allowed"),
        ("project_tree", "capability_not_granted"),
        ("write_file", "unknown_capability"),
    ] {
        let out = run(
            root.path(),
            &[
                "--config",
                example.to_str().unwrap(),
                "--json",
                "security",
                "explain",
                operation,
            ],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(value["authorization"]["code"], expected);
    }
    assert!(!example.parent().unwrap().join(".anvilyn").exists());
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn guided_project_walkthrough_runs_real_stdio_inspection_denial_redaction_audit_and_eof() {
    let root = tempfile::tempdir().unwrap();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/project-understanding");
    std::fs::create_dir(root.path().join("src")).unwrap();
    for path in ["anvilyn.toml", "package.json", "src/index.js"] {
        std::fs::copy(fixture.join(path), root.path().join(path)).unwrap();
    }
    std::fs::write(
        root.path().join(".env"),
        "TOKEN=walkthrough-secret-fixture\n",
    )
    .unwrap();
    std::fs::write(
        root.path().join("src/private.js"),
        "const api_key = 'walkthrough-secret-fixture';\n",
    )
    .unwrap();
    let original = std::fs::read(root.path().join("anvilyn.toml")).unwrap();
    let onboarding = run(root.path(), &["onboard", "--json"]);
    assert!(
        onboarding.status.success(),
        "{}",
        String::from_utf8_lossy(&onboarding.stderr)
    );
    let report: Value = serde_json::from_slice(&onboarding.stdout).unwrap();
    assert_eq!(report["diagnostics"]["mcp_tools"], 9);
    let mut client = Client::new(root.path());
    client.initialize();
    let tools = client.request("tools/list", json!({}));
    let tools = tools["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 9);
    let names = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    let expected = [
        "project_inspect",
        "project_tree",
        "project_search",
        "project_context",
        "capabilities_list",
        "capabilities_inspect",
        "skills_list",
        "skills_validate",
        "audit_recent",
    ]
    .into_iter()
    .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names, expected);
    assert!(
        tools
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    assert!(!tools.iter().any(|t| t["name"] == "git_inspect"));
    let inspected = client.request(
        "tools/call",
        json!({"name":"project_inspect","arguments":{}}),
    );
    assert_eq!(inspected["result"]["isError"], false);
    assert!(inspected.to_string().contains("Node.js"));
    let context = client.request(
        "tools/call",
        json!({"name":"project_context","arguments":{}}),
    );
    assert_eq!(context["result"]["isError"], false);
    assert!(context.to_string().contains("src/index.js"));
    let denied = client.request(
        "tools/call",
        json!({"name":"project_tree","arguments":{"path":"../walkthrough-secret-fixture"}}),
    );
    assert_eq!(denied["result"]["isError"], true);
    assert!(!denied.to_string().contains("walkthrough-secret-fixture"));
    let search = client.request(
        "tools/call",
        json!({"name":"project_search","arguments":{"query":"walkthrough-secret-fixture"}}),
    );
    assert_eq!(search["result"]["isError"], false);
    assert!(!search.to_string().contains("walkthrough-secret-fixture"));
    let audit = client.request(
        "tools/call",
        json!({"name":"audit_recent","arguments":{"limit":20}}),
    );
    assert_eq!(audit["result"]["isError"], false);
    client.eof();
    let log = std::fs::read_to_string(root.path().join(".anvilyn/audit.jsonl")).unwrap();
    for operation in [
        "project_inspect",
        "project_context",
        "runtime_start",
        "runtime_stop",
    ] {
        assert!(log.contains(operation));
    }
    assert!(log.contains("denied"));
    assert!(!log.contains("walkthrough-secret-fixture"));
    assert!(!log.contains("src/index.js"));
    assert_eq!(
        std::fs::read(root.path().join("anvilyn.toml")).unwrap(),
        original
    );
}
