//! Offline, owner-invoked diagnostics. Findings never contain caller data.
use anvilyn_core::{Config, Error, Result, TOOLS, resolve_git_executable};
use anvilyn_mcp::Runtime;
use anvilyn_policy::Policy;
use serde_json::{Value, json};

pub(crate) struct Diagnosis {
    pub report: Value,
    pub failure: Option<Error>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Pass,
    Warn,
    Fail,
}
impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }
    fn severity(self) -> &'static str {
        match self {
            Self::Pass => "info",
            Self::Warn => "warning",
            Self::Fail => "error",
        }
    }
}
struct Finding {
    id: &'static str,
    status: Status,
    description: &'static str,
    why: &'static str,
    remediation: &'static str,
    user_action_required: bool,
}
fn finding(
    id: &'static str,
    status: Status,
    description: &'static str,
    why: &'static str,
    remediation: &'static str,
    user_action_required: bool,
) -> Finding {
    Finding {
        id,
        status,
        description,
        why,
        remediation,
        user_action_required,
    }
}
fn finish(mut report: Value, findings: Vec<Finding>, failure: Option<Error>) -> Diagnosis {
    let pass = findings.iter().filter(|v| v.status == Status::Pass).count();
    let warn = findings.iter().filter(|v| v.status == Status::Warn).count();
    let fail = findings.iter().filter(|v| v.status == Status::Fail).count();
    let status = if fail > 0 || failure.is_some() {
        Status::Fail
    } else if warn > 0 {
        Status::Warn
    } else {
        Status::Pass
    };
    report["summary"] = json!({"status":status.label(),"pass":pass,"warn":warn,"fail":fail});
    report["findings"] = Value::Array(
        findings
            .into_iter()
            .map(|v| {
                json!({
                    "id":v.id,"status":v.status.label(),"severity":v.status.severity(),
                    "description":v.description,"why":v.why,"remediation":v.remediation,
                    "user_action_required":v.user_action_required
                })
            })
            .collect(),
    );
    if let Some(error) = &failure {
        report["error"] = json!({"code":error.code(),"message":error.safe_message()});
    }
    Diagnosis { report, failure }
}

/// Preserve actual runtime startup/shutdown, without executing tools, external
/// programs, network requests or configuration/permission repair.
pub(crate) fn diagnose(configuration: Result<Config>) -> Diagnosis {
    let backend = if cfg!(windows) {
        "protected_dacl"
    } else if cfg!(unix) {
        "private_unix_modes"
    } else {
        "unsupported"
    };
    let mut report = json!({
        "schema_version":1,"scope":"local_runtime_initialization",
        "health":{"state":"unavailable","ready":false,"read_only":true,"version":env!("CARGO_PKG_VERSION"),"transport":"stdio"},
        "configuration":"not_checked","policy":"not_checked","audit":"not_checked","mcp_tools":null,"capability_decisions":null,
        "git_inspection":"available when git is installed and metadata is supported","git_candidate":"not_checked",
        "runtime_lifecycle":"not_started",
        "platform":{"os":std::env::consts::OS,"architecture":std::env::consts::ARCH,"audit_backend":backend},
        "not_assessed":["named_mcp_client_connectivity","external_mcp_servers","dependency_advisories","git_version_and_repository_compatibility","tool_execution","provider_integrations"],
        "limitations":["Application policy is not an OS sandbox or protection against same-user/admin processes.","Doctor initializes private audit storage and records runtime startup/shutdown; it never repairs existing stores.","PASS describes the performed local check, not public-release readiness or universal platform/client compatibility."]
    });
    let mut findings = vec![
        finding(
            "runtime_installation",
            Status::Pass,
            "The executable started.",
            "A built ANVILYN binary does not need a Rust installation to run.",
            "Use the reviewed source-build instructions when rebuilding or upgrading.",
            false,
        ),
        finding(
            "platform_backend",
            if backend == "unsupported" {
                Status::Warn
            } else {
                Status::Pass
            },
            if cfg!(windows) {
                "The Windows protected-DACL backend is selected."
            } else if cfg!(unix) {
                "The Unix private-mode backend is selected."
            } else {
                "No supported audit permission backend is selected."
            },
            "Backend selection is build metadata; actual audit access is tested by initialization below.",
            "Consult the source-bound native validation report for tested operating systems and filesystems.",
            backend == "unsupported",
        ),
    ];
    let config = match configuration {
        Ok(value) => value,
        Err(error) => {
            report["configuration"] = json!("invalid");
            findings.push(finding("configuration", Status::Fail, "Configuration could not be loaded and validated.",
                "Readiness cannot be established without a valid owner-controlled root and read-only configuration.",
                "Check the selected --config file against docs/CONFIGURATION.md, including fields, root confinement and limits.", true));
            return finish(report, findings, Some(error));
        }
    };
    report["configuration"] = json!("valid");
    findings.push(finding(
        "configuration",
        Status::Pass,
        "Configuration passed strict validation.",
        "Unsupported fields, expanded authority and invalid bounds are rejected.",
        "Keep configuration owner-controlled; use config show to review it locally.",
        false,
    ));
    let policy = match Policy::new(&config) {
        Ok(value) => value,
        Err(error) => {
            report["policy"] = json!("invalid");
            findings.push(finding("policy_integrity", Status::Fail, "The policy could not establish its project boundary.",
                "Canonical root handles and valid exclusions are required before audit or tool access.",
                "Review root accessibility and exclusion glob syntax; preserve the documented security restrictions.", true));
            return finish(report, findings, Some(error));
        }
    };
    report["policy"] = json!("read_only");
    findings.push(finding("policy_integrity", Status::Pass, "The read-only policy and root boundary initialized.",
        "The fixed capability ceiling, owner grants and hard exclusions remain enforced at invocation.",
        "Use security inspect or security explain to review actual capability decisions.", false));
    let tools = TOOLS
        .iter()
        .filter(|name| policy.authorize(name).is_ok())
        .count();
    report["mcp_tools"] = json!(tools);
    report["capability_decisions"] =
        json!(TOOLS.iter().map(|operation| {
        json!({"operation":operation,"authorization":policy.explain_capability(operation)})
    }).collect::<Vec<_>>());
    findings.push(finding("capabilities", if tools == 0 { Status::Warn } else { Status::Pass },
        if tools == 0 { "No MCP tools are permitted by this configuration." } else { "The permitted MCP tool count was derived from the actual policy." },
        "Discovery filters the fixed read-only ceiling using these same authorization decisions.",
        if tools == 0 { "Keep an empty allowlist if intentional; otherwise review security inspect before any owner-approved change." } else { "Resource validation, audit and argument checks still apply when invoking a tool." }, tools == 0));
    if policy.authorize("git_inspect").is_err() {
        report["git_candidate"] = json!("not_required");
        findings.push(finding(
            "git_executable",
            Status::Pass,
            "Git inspection is not permitted; no executable was searched.",
            "Owner-disabled or ungranted optional capabilities need no integration dependency.",
            "No action is required; keep the narrower policy if intentional.",
            false,
        ));
    } else {
        let found = resolve_git_executable(&[policy.root()]).is_ok();
        report["git_candidate"] = json!(if found { "present" } else { "unavailable" });
        findings.push(finding("git_executable", if found { Status::Pass } else { Status::Warn },
            if found { "An external Git executable candidate was located; it was not executed." } else { "No permitted external Git executable candidate was found." },
            "Git inspection is optional; candidate presence does not verify its version or repository metadata compatibility.",
            if found { "Only an actual git_inspect invocation checks repository compatibility under its existing restrictions." } else { "Install a trusted Git executable outside the project and use an absolute PATH entry, or keep Git inspection disabled." }, !found));
    }
    let runtime = match Runtime::new(config) {
        Ok(value) => value,
        Err(error) => {
            let audit_error = matches!(&error, Error::Storage(_));
            if audit_error {
                report["audit"] = json!("failed");
            }
            findings.push(finding(if audit_error { "audit_storage" } else { "runtime_initialization" }, Status::Fail,
                if audit_error { "Private audit storage could not initialize." } else { "Runtime revalidation failed after the initial policy check." },
                "Runtime operations fail closed without valid private audit storage and successful initialization.",
                "Stop affected runtimes; review access, capacity and history with the owner. Preserve history and do not reset ACLs or delete records to bypass refusal.", true));
            return finish(report, findings, Some(error));
        }
    };
    report["health"] = runtime.health();
    report["audit"] = json!("ready");
    findings.push(finding("audit_storage", Status::Pass, "Private audit initialization and the startup record succeeded.",
        "The existing storage path enforces platform permissions, object checks, locking and bounded metadata records.",
        "Keep audit history private and monitor capacity; no automatic repair or rotation is performed.", false));
    match runtime.shutdown() {
        Ok(()) => {
            report["runtime_lifecycle"] = json!("stopped");
            findings.push(finding("runtime_shutdown", Status::Pass, "Runtime shutdown and its audit record succeeded.",
                "Doctor checks this invocation, not a persistent daemon or another MCP client.",
                "Use the documented STDIO integration tests to verify an intended client separately.", false));
            finish(report, findings, None)
        }
        Err(error) => {
            report["health"]["ready"] = json!(false);
            report["health"]["state"] = json!("unhealthy");
            report["audit"] = json!("failed");
            report["runtime_lifecycle"] = json!("stopped_with_audit_failure");
            findings.push(finding("runtime_shutdown", Status::Fail, "Runtime shutdown could not persist its required audit record.",
                "Startup success alone does not establish complete audit readiness.",
                "Preserve the existing history and review audit capacity/access with the owner before starting another runtime.", true));
            finish(report, findings, Some(error))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_forces_failure_even_without_a_failed_finding_and_cannot_echo_details() {
        let diagnosis = finish(
            json!({}),
            vec![],
            Some(Error::Storage("private-error-fixture".into())),
        );
        assert_eq!(diagnosis.report["summary"]["status"], "FAIL");
        assert_eq!(diagnosis.report["error"]["code"], "storage_error");
        assert!(diagnosis.failure.is_some());
        assert!(
            !diagnosis
                .report
                .to_string()
                .contains("private-error-fixture")
        );
    }

    #[test]
    fn optional_warning_has_warning_severity_and_does_not_become_a_required_failure() {
        let diagnosis = finish(
            json!({}),
            vec![
                finding(
                    "installation",
                    Status::Pass,
                    "Started",
                    "Local",
                    "None",
                    false,
                ),
                finding(
                    "optional_git",
                    Status::Warn,
                    "Missing",
                    "Optional",
                    "Review installation",
                    true,
                ),
            ],
            None,
        );
        assert_eq!(
            diagnosis.report["summary"],
            json!({"status":"WARN","pass":1,"warn":1,"fail":0})
        );
        assert_eq!(diagnosis.report["findings"][1]["severity"], "warning");
        assert!(diagnosis.failure.is_none());
    }
}
