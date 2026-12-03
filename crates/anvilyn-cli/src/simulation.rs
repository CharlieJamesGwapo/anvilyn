//! Owner-selected request input only; no runtime, MCP or tool invocation.
use anvilyn_core::{Config, Error, Result};
use anvilyn_policy::{Policy, SimulationReport, SimulationRequest};
use std::{io::Read, path::Path};

pub(crate) fn run(config_path: Option<&Path>, workflow: &str) -> Result<SimulationReport> {
    // A simulation requires an actual owner configuration: unlike older CLI
    // commands it never infers a broad default when the file is missing.
    let config = Config::load(config_path.unwrap_or(Path::new("anvilyn.toml")))?;
    let policy = Policy::new(&config)?;
    let bytes = if workflow == "-" {
        let mut bytes = Vec::new();
        std::io::stdin()
            .lock()
            .take(65_537)
            .read_to_end(&mut bytes)?;
        bytes
    } else {
        // Existing capability-relative, nonblocking, no-follow bounded reader
        // also enforces file_read, configured limits and hard exclusions.
        policy.read_bytes(workflow)?
    };
    if bytes.len() > 65_536 {
        return Err(Error::InvalidInput(
            "simulation input exceeds 64 KiB".into(),
        ));
    }
    let request: SimulationRequest = serde_json::from_slice(&bytes)
        .map_err(|_| Error::InvalidInput("malformed simulation request".into()))?;
    policy.simulate(&request)
}
