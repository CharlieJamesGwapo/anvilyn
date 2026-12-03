use anvilyn_core::{Config, TOOLS};
use anvilyn_policy::{Policy, SimulationRequest, SimulationStep};

fn request(names: &[&str]) -> SimulationRequest {
    SimulationRequest {
        schema_version: 1,
        steps: names
            .iter()
            .map(|name| SimulationStep {
                capability: (*name).into(),
            })
            .collect(),
    }
}

#[test]
fn simulation_preserves_order_and_distinguishes_grants_from_unknown_operations() {
    let root = tempfile::tempdir().unwrap();
    let mut config = Config::default_at(root.path()).unwrap();
    config.permissions.capabilities = vec!["project_inspect".into()];
    let policy = Policy::new(&config).unwrap();
    let report = policy
        .simulate(&request(&[
            "project_inspect",
            "project_tree",
            "secret_unknown",
            "project_inspect",
        ]))
        .unwrap();
    assert!(report.simulation);
    assert!(!report.approval_granted);
    assert_eq!(report.scope, "capability_gate_only");
    assert_eq!(report.summary.allowed, 2);
    assert_eq!(report.summary.denied, 2);
    assert_eq!(report.summary.approval_required, 0);
    assert_eq!(report.decisions[0].decision, "allowed");
    assert_eq!(
        report.decisions[1].authorization.code,
        "capability_not_granted"
    );
    assert_eq!(
        report.decisions[1].missing_permissions,
        ["capability_grant"]
    );
    assert_eq!(report.decisions[2].capability, None);
    assert_eq!(report.decisions[2].authorization.code, "unknown_capability");
    assert_eq!(report.decisions[2].approval_required, None);
    assert_eq!(report.decisions[3].index, 3);
    assert!(!root.path().join(".anvilyn").exists());
}

#[test]
fn simulation_reuses_actual_authorization_and_restrictions_for_every_tool() {
    let root = tempfile::tempdir().unwrap();
    for read in [false, true] {
        for git in [false, true] {
            let mut config = Config::default_at(root.path()).unwrap();
            config.permissions.file_read = read;
            config.permissions.git_inspect = git;
            let policy = Policy::new(&config).unwrap();
            let report = policy.simulate(&request(&TOOLS)).unwrap();
            for (name, step) in TOOLS.iter().zip(&report.decisions) {
                let want = if !read && (name.starts_with("project_") || name.starts_with("skills_"))
                {
                    "file_read_disabled"
                } else if !git && *name == "git_inspect" {
                    "git_inspection_disabled"
                } else {
                    "allowed"
                };
                assert_eq!(step.authorization.code, want);
                assert_eq!(step.authorization.allowed, policy.authorize(name).is_ok());
                assert_eq!(step.approval_required, Some(false));
            }
        }
    }
}

#[test]
fn unsupported_execution_is_denied_without_inventing_an_approval() {
    let root = tempfile::tempdir().unwrap();
    let policy = Policy::new(&Config::default_at(root.path()).unwrap()).unwrap();
    let report = policy
        .simulate(&request(&[
            "shell_execution",
            "file_write",
            "network_access",
        ]))
        .unwrap();
    assert_eq!(report.summary.denied, 3);
    assert_eq!(report.summary.approval_required, 0);
    assert_eq!(report.approval_model, "not_implemented");
    assert!(!report.approval_granted);
    for step in report.decisions {
        assert!(!step.authorization.allowed);
    }
}

#[test]
fn simulation_rejects_unsupported_versions_invalid_names_and_step_budgets() {
    let root = tempfile::tempdir().unwrap();
    let policy = Policy::new(&Config::default_at(root.path()).unwrap()).unwrap();
    let mut invalid = vec![
        request(&[]),
        request(&[""]),
        request(&["secret\nvalue"]),
        request(&["EXECUTE"]),
        request(&["https://private.example"]),
    ];
    let mut version = request(&["project_inspect"]);
    version.schema_version = 2;
    invalid.push(version);
    let mut oversized = request(&["project_inspect"]);
    oversized.steps = (0..129)
        .map(|_| SimulationStep {
            capability: "project_inspect".into(),
        })
        .collect();
    invalid.push(oversized);
    invalid.push(SimulationRequest {
        schema_version: 1,
        steps: vec![SimulationStep {
            capability: "x".repeat(65),
        }],
    });
    for input in invalid {
        assert_eq!(policy.simulate(&input).unwrap_err().code(), "invalid_input");
    }
    assert_eq!(
        policy
            .simulate(&request(&vec!["project_inspect"; 128]))
            .unwrap()
            .summary
            .allowed,
        128
    );
}
