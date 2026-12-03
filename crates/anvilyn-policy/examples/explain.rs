//! Minimal no-model, no-audit-write use of the current capability policy API.
use anvilyn_core::Config;
use anvilyn_policy::Policy;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::current_dir()?;
    let policy = Policy::new(&Config::default_at(&root)?)?;
    let operation = "project_inspect";
    let decision = policy.explain_capability(operation);
    println!("{operation}: {} — {}", decision.code, decision.explanation);
    Ok(())
}
