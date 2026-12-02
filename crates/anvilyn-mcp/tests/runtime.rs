use anvilyn_core::{Config, TOOLS};
use anvilyn_mcp::{Runtime, tool_definitions};
use serde_json::json;

fn fixture() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname='fixture'\nversion='0.1.0'\n",
    )
    .unwrap();
    std::fs::write(d.path().join("main.rs"), "fn main() {}\n").unwrap();
    std::fs::create_dir_all(d.path().join("skills/review")).unwrap();
    std::fs::write(
        d.path().join("skills/review/SKILL.md"),
        "---\nname: review\ndescription: Review local code safely.\n---\nRead source files.\n",
    )
    .unwrap();
    d
}
#[test]
fn dispatcher_implements_and_audits_every_initial_tool() {
    let d = fixture();
    let rt = Runtime::new(Config::default_at(d.path()).unwrap()).unwrap();
    for (name, args) in [
        ("project_inspect", json!({})),
        ("project_tree", json!({"path":".","depth":2})),
        (
            "project_search",
            json!({"path":".","query":"main","limit":5}),
        ),
        ("project_context", json!({})),
        ("capabilities_list", json!({})),
        ("capabilities_inspect", json!({"name":"project_tree"})),
        ("skills_list", json!({})),
        ("skills_validate", json!({})),
        ("git_inspect", json!({})),
        ("audit_recent", json!({"limit":30})),
    ] {
        assert!(rt.invoke(name, args).is_ok(), "tool {name} must work");
    }
    let log = rt.audit.recent(100).unwrap().to_string();
    for name in TOOLS {
        assert!(log.contains(name), "missing audit {name}");
    }
}
#[test]
fn typed_validation_denial_and_shutdown_are_enforced() {
    let d = fixture();
    let mut config = Config::default_at(d.path()).unwrap();
    config
        .permissions
        .capabilities
        .retain(|n| n != "project_context");
    let rt = Runtime::new(config).unwrap();
    assert!(rt.invoke("project_context", json!({})).is_err());
    assert!(
        rt.invoke(
            "project_search",
            json!({"query":"main","network_access":true})
        )
        .is_err()
    );
    assert!(rt.invoke("project_tree", json!({"path":"../"})).is_err());
    assert!(rt.invoke("project_search", json!({"query":3})).is_err());
    assert!(
        rt.invoke("project_search", json!({"query":"x".repeat(9000)}))
            .is_err()
    );
    assert!(rt.invoke("unknown", json!({})).is_err());
    let log = rt.audit.recent(100).unwrap().to_string();
    assert!(log.contains("denied"));
    assert!(log.contains("invalid"));
    rt.shutdown().unwrap();
    assert_eq!(rt.health()["ready"], false);
    assert!(rt.invoke("project_inspect", json!({})).is_err());
}
#[test]
fn schemas_are_typed_and_read_only() {
    let tools = tool_definitions();
    assert_eq!(tools.len(), 10);
    for tool in tools {
        assert!(TOOLS.contains(&tool.name.as_ref()));
        assert_eq!(tool.input_schema.get("type").unwrap(), "object");
        assert_eq!(
            tool.input_schema.get("additionalProperties").unwrap(),
            false
        );
        assert_eq!(tool.annotations.unwrap().read_only_hint, Some(true));
    }
}
#[test]
fn audit_failure_prevents_invocation_output() {
    let d = fixture();
    let rt = Runtime::new(Config::default_at(d.path()).unwrap()).unwrap();
    let f = std::fs::OpenOptions::new()
        .write(true)
        .open(d.path().join(".anvilyn/audit.jsonl"))
        .unwrap();
    f.set_len(16 * 1024 * 1024).unwrap();
    assert!(rt.invoke("project_inspect", json!({})).is_err());
}
