//! Shared configuration, errors and runtime lifecycle; no project operations.
mod config;
mod executables;
mod lifecycle;

pub use config::*;
pub use executables::resolve_git_executable;
pub use lifecycle::*;

/// The complete v0.1 read-only capability ceiling.
pub const TOOLS: [&str; 10] = [
    "project_inspect",
    "project_tree",
    "project_search",
    "project_context",
    "capabilities_list",
    "capabilities_inspect",
    "skills_list",
    "skills_validate",
    "git_inspect",
    "audit_recent",
];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("operation denied: {0}")]
    Denied(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("filesystem operation failed")]
    Io(#[from] std::io::Error),
    #[error("audit storage error: {0}")]
    Storage(String),
    #[error("Git inspection error: {0}")]
    Git(String),
    #[error("skill error: {0}")]
    Skill(String),
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Config(_) => "configuration_error",
            Self::Denied(_) => "permission_denied",
            Self::InvalidInput(_) => "invalid_input",
            Self::Io(_) => "filesystem_error",
            Self::Storage(_) => "storage_error",
            Self::Git(_) => "git_error",
            Self::Skill(_) => "skill_error",
        }
    }

    /// Safe client-facing errors never contain raw paths, arguments or content.
    pub fn safe_message(&self) -> &'static str {
        match self {
            Self::Config(_) => "Invalid configuration",
            Self::Denied(_) => "Operation denied by project policy",
            Self::InvalidInput(_) => "Invalid operation parameters",
            Self::Io(_) => "Filesystem operation failed",
            Self::Storage(_) => "Audit storage unavailable",
            Self::Git(_) => "Git inspection failed",
            Self::Skill(_) => "Skill validation or installation failed",
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
