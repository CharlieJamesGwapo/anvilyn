use anvilyn_core::{Config, TOOLS};
use anvilyn_policy::Policy;

#[test]
fn explanation_matches_authorization_for_every_capability_and_restriction() {
    let root = tempfile::tempdir().unwrap();
    for read in [false, true] {
        for git in [false, true] {
            for granted in [false, true] {
                let mut config = Config::default_at(root.path()).unwrap();
                config.permissions.file_read = read;
                config.permissions.git_inspect = git;
                if !granted {
                    config.permissions.capabilities.clear();
                }
                let policy = Policy::new(&config).unwrap();
                for operation in TOOLS
                    .iter()
                    .copied()
                    .chain(["write_file", "untrusted-secret-value"])
                {
                    let result = policy.explain_capability(operation);
                    assert_eq!(result.allowed, policy.authorize(operation).is_ok());
                    let expected = if !TOOLS.contains(&operation) {
                        "unknown_capability"
                    } else if !granted {
                        "capability_not_granted"
                    } else if !read
                        && (operation.starts_with("project_") || operation.starts_with("skills_"))
                    {
                        "file_read_disabled"
                    } else if !git && operation == "git_inspect" {
                        "git_inspection_disabled"
                    } else {
                        "allowed"
                    };
                    assert_eq!(result.code, expected);
                    assert!(!result.explanation.contains("untrusted-secret-value"));
                }
            }
        }
    }
}
