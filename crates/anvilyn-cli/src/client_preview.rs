//! Owner-facing configuration only. Never reads client settings or starts a runtime/client.
use anvilyn_core::{Config, Error, Result};
use anvilyn_policy::Policy;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(crate) fn selected_config(path: Option<&Path>) -> &Path {
    path.unwrap_or(Path::new("anvilyn.toml"))
}

fn path_text(path: &Path) -> Result<&str> {
    let text = path.to_str().ok_or_else(invalid_path)?;
    if text.is_empty() || text.len() > 32_768 || text.chars().any(char::is_control) {
        return Err(invalid_path());
    }
    Ok(text)
}
fn invalid_path() -> Error {
    Error::InvalidInput("client paths must be bounded UTF-8 without control characters".into())
}
pub(crate) fn current_executable() -> Result<String> {
    let executable = std::env::current_exe()
        .map_err(|_| Error::Config("current executable is unavailable".into()))?;
    Ok(path_text(&executable)?.to_owned())
}

/// Preserve the selected filename, without resolving a final link into a different file.
/// The future server revalidates its configuration; a preview is not a launch-time binding.
pub(crate) fn absolute_config(path: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent
        .canonicalize()
        .map_err(|_| Error::Config("configuration directory is unavailable".into()))?;
    let name = path.file_name().ok_or_else(invalid_path)?;
    let absolute = parent.join(name);
    path_text(&absolute)?;
    Ok(absolute)
}

// JSON/TOML escaping alone does not prevent client settings interpolation.
// Reject active syntax rather than guessing a version-dependent escape sequence.
fn validate_client_literal(client: &str, path: &str) -> Result<()> {
    let interpolates = match client {
        "claude-code" => path.contains("${"),
        "gemini-cli" | "cursor" => path.contains('$'),
        "opencode-v1" | "opencode-v2" => path.contains("{env:") || path.contains("{file:"),
        _ => false,
    };
    if interpolates {
        return Err(Error::InvalidInput(
            "selected path contains client interpolation syntax".into(),
        ));
    }
    Ok(())
}

pub(crate) fn preview(path: Option<&Path>, client: &str) -> Result<Value> {
    if ![
        "codex",
        "claude-code",
        "cursor",
        "gemini-cli",
        "opencode-v1",
        "opencode-v2",
    ]
    .contains(&client)
    {
        return Err(Error::InvalidInput(
            "unsupported client schema; see client preview --help".into(),
        ));
    }
    let selected = selected_config(path);
    let config_path = absolute_config(selected)?;
    // Real configuration is mandatory: a client may launch from an unrelated directory.
    // Validate policy too, so an invalid exclusion cannot produce a usable-looking entry.
    let config = Config::load(&config_path)?;
    let _policy = Policy::new(&config)?;
    let executable = current_executable()?;
    validate_client_literal(client, &executable)?;
    validate_client_literal(client, path_text(&config_path)?)?;
    let args = json!(["--config", path_text(&config_path)?, "mcp"]);
    let configuration = match client {
        "codex" => json!({"mcp_servers":{"anvilyn":{"command":executable,"args":args}}}),
        "opencode-v1" => {
            json!({"mcp":{"anvilyn":{"type":"local","command":[executable,"--config",path_text(&config_path)?,"mcp"]}}})
        }
        "opencode-v2" => {
            json!({"mcp":{"servers":{"anvilyn":{"type":"local","command":[executable,"--config",path_text(&config_path)?,"mcp"]}}}})
        }
        "gemini-cli" => {
            json!({"mcpServers":{"anvilyn":{"command":executable,"args":args,"trust":false}}})
        }
        _ => json!({"mcpServers":{"anvilyn":{"command":executable,"args":args}}}),
    };
    let format = if client == "codex" { "toml" } else { "json" };
    let snippet = if client == "codex" {
        toml::to_string_pretty(&configuration)
            .map_err(|_| Error::Config("cannot serialize client preview".into()))?
    } else {
        serde_json::to_string_pretty(&configuration)
            .map_err(|_| Error::Config("cannot serialize client preview".into()))?
    };
    Ok(json!({
        "schema_version":1,"client":client,"format":format,"preview_only":true,
        "client_executed":false,"configuration":configuration,"snippet":snippet,
        "next_action":"Review the native snippet and merge only its anvilyn entry into the settings for your installed client version. Preserve unrelated entries and client trust/approval controls.",
        "not_assessed":["client_installation","client_version_compatibility","client_connection","provider_data_handling","runtime_audit_readiness"],
        "limitations":["Paths intentionally identify the selected local executable/configuration; review before sharing.","This validates the current configuration/policy snapshot, not a future launch or named-client connection.","Client settings and workspace trust are never changed; Gemini may suppress an untrusted project."]
    }))
}
