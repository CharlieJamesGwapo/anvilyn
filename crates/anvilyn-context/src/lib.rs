//! Bounded, local project context. File content always crosses the central policy boundary.
mod git;
mod manifests;
mod planning;
mod receipts;
mod source_view;
mod traversal;

use anvilyn_core::Result;
use anvilyn_policy::Policy;
use serde_json::{Value, json};

pub use git::git_inspect;
pub use planning::{PlanRequest, plan};
pub use receipts::MAX_REPORT_BYTES as MAX_CONTEXT_PLAN_BYTES;
pub use receipts::{
    ContextPlan, Fragment, LimitHit, MatchReason, PlanLimits, PlanStats, VerificationEntry,
    VerificationReport, decode_plan, verify,
};
pub use traversal::{search, tree};

/// Inspect recognized root manifests without executing or returning their contents.
pub fn inspect(policy: &Policy) -> Result<Value> {
    policy.authorize("project_inspect")?;
    manifests::inspect_inner(policy)
}

/// Build one bounded context snapshot. Git information is optional when separately denied.
pub fn context(policy: &Policy) -> Result<Value> {
    policy.authorize("project_context")?;
    let project = manifests::inspect_inner(policy)?;
    let tree = traversal::tree_inner(policy, ".", policy.config().limits.max_depth)?;
    let git = if policy.authorize("git_inspect").is_ok() {
        git::inspect_inner(policy)?
    } else {
        json!({"available":false,"reason":"not_authorized"})
    };
    Ok(json!({"project":project,"tree":tree,"git":git,"local_only":true}))
}
