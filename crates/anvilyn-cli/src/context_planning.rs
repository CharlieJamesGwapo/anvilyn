//! CLI-only adapters. Caller owns mandatory Runtime audit and shutdown; no MCP/client execution.
use super::ContextCommand;
use anvilyn_context::{MAX_CONTEXT_PLAN_BYTES, PlanRequest};
use anvilyn_core::{Error, Result};
use anvilyn_policy::Policy;
use serde_json::Value;
use std::io::Read;

pub(crate) fn run(policy: &Policy, command: &ContextCommand) -> Result<Value> {
    // Check before even reading receipt input, including stdin.
    policy.authorize("project_context")?;
    policy.authorize("project_search")?;
    match command {
        ContextCommand::Plan {
            task,
            max_bytes,
            max_files,
        } => {
            let request = PlanRequest {
                task: task.clone(),
                max_bytes: *max_bytes,
                max_files: max_files.unwrap_or(8.min(policy.config().limits.max_results)),
            };
            serde_json::to_value(anvilyn_context::plan(policy, &request)?)
                .map_err(|_| Error::InvalidInput("cannot encode context plan".into()))
        }
        ContextCommand::Verify { plan } => {
            let bytes = if plan == "-" {
                let mut bytes = Vec::new();
                std::io::stdin()
                    .lock()
                    .take(MAX_CONTEXT_PLAN_BYTES as u64 + 1)
                    .read_to_end(&mut bytes)?;
                bytes
            } else {
                policy.read_bytes_limited(plan, MAX_CONTEXT_PLAN_BYTES as u64)?
            };
            let receipt = anvilyn_context::decode_plan(&bytes)?;
            serde_json::to_value(anvilyn_context::verify(policy, &receipt)?)
                .map_err(|_| Error::InvalidInput("cannot encode context verification".into()))
        }
    }
}

/// Internal completed-status signal: the structured report was valid, but sources did not all match.
#[derive(Debug)]
pub(crate) struct SourcesNotFresh;
impl std::fmt::Display for SourcesNotFresh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("context sources are not all fresh")
    }
}
impl std::error::Error for SourcesNotFresh {}
