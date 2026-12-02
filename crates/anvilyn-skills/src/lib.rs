//! Portable Agent Skills are untrusted data. Discovery never executes instructions;
//! installation is a separate owner-only API, never an MCP capability.
mod discovery;
mod git;
mod install;

pub use discovery::{inspect, list, validate};
pub use git::install_git;
pub use install::{install_local, updates, updates_from_local};
