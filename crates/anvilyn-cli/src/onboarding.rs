//! Guided owner workflow. Actual local checks come exclusively from Doctor.
use crate::{client_preview, doctor};
use anvilyn_core::Config;
use serde_json::json;
use std::path::Path;

pub(crate) fn diagnose(path: Option<&Path>) -> doctor::Diagnosis {
    let launch = client_preview::absolute_config(client_preview::selected_config(path))
        .and_then(|config| Ok((config, client_preview::current_executable()?)));
    let (configuration, command) = match launch {
        Ok((path, executable)) => (Config::load(&path), Some((path, executable))),
        Err(error) => (Err(error), None),
    };
    let audit_limit = configuration
        .as_ref()
        .map_or(1, |config| config.limits.max_results.min(20))
        .to_string();
    let diagnosis = doctor::diagnose(configuration);
    let summary = diagnosis.report["summary"].clone();
    let mut steps = Vec::new();
    if summary["status"] != "PASS" {
        steps.push(json!({"id":"review_findings","command":null,
            "action":"Read each diagnostic finding and its remediation. Preserve audit history and intentional restrictions; no repair or permission change is performed."}));
    }
    if diagnosis.failure.is_none()
        && let Some((path, executable)) = command
    {
        let step = |id: &str, args: &[&str], action: &str| {
            let mut command = vec![json!(executable), json!("--config"), json!(path)];
            command.extend(args.iter().map(|arg| json!(arg)));
            json!({"id":id,"command":command,"action":action})
        };
        steps.push(step("review_policy", &["security", "inspect"], "Review effective capability gates; an allowed gate still requires resource validation and audit at invocation."));
        for (operation, id, args, action) in [
            (
                "project_inspect",
                "inspect_project",
                vec!["inspect"],
                "Inspect recognized project metadata without running project scripts.",
            ),
            (
                "project_context",
                "inspect_context",
                vec!["context"],
                "Inspect bounded project context; returned context may contain project names and paths.",
            ),
            (
                "audit_recent",
                "review_audit",
                vec!["audit", "--limit", &audit_limit],
                "Review recent metadata-only audit events; no tool arguments or project content are recorded.",
            ),
        ] {
            let allowed = diagnosis.report["capability_decisions"]
                .as_array()
                .is_some_and(|decisions| {
                    decisions.iter().any(|d| {
                        d["operation"] == operation && d["authorization"]["allowed"] == true
                    })
                });
            if allowed {
                steps.push(step(id, &args, action));
            }
        }
        steps.push(step("preview_client", &["client", "preview", "codex"], "Preview a client entry; replace codex with the schema for your installed client. Review and merge manually, preserving unrelated settings and client trust/approval controls."));
    }
    let lifecycle_recorded = diagnosis.report["runtime_lifecycle"] == "stopped";
    doctor::Diagnosis {
        report: json!({
            "schema_version":1,"scope":"guided_local_project_readiness","summary":summary,
            "diagnostics":diagnosis.report,"next_steps":steps,"automatic_changes":false,
            "audit_lifecycle_records":lifecycle_recorded,"client_connectivity":"not_assessed",
            "command_format":"Argument arrays, not shell strings. Use the quoting rules for your shell if entering them manually.",
            "not_assessed":["named_client_connectivity","client_version_compatibility","provider_data_handling","dependency_advisories","public_release_readiness"],
            "limitations":["This command attempts Doctor startup/shutdown and may create private audit state; it does not run project tools or scripts.","Capability decisions describe the configured gate only; path, budget and audit checks still apply at use.","A local runtime does not prevent your MCP client from sending returned context to its model provider.","No configuration, permissions, client settings or trust controls are automatically changed."]
        }),
        failure: diagnosis.failure,
    }
}
