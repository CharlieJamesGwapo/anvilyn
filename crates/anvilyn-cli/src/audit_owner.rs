//! Owner-only existing-store operations, intentionally outside Runtime bootstrap.
use super::AuditCommand;
use anvilyn_core::{Config, Error, Result};
use anvilyn_policy::Policy;
use serde_json::{Value, json};
use std::path::Path;
pub fn run(config: Option<&Path>, command: &AuditCommand) -> Result<(Value, bool)> {
    let config = Config::load(config.unwrap_or(Path::new("anvilyn.toml")))?;
    let policy = Policy::new(&config)?;
    policy.authorize("audit_recent")?;
    match command {
        AuditCommand::Verify { active, archive } => {
            let report = anvilyn_audit::verify(policy.root(), *active, archive);
            let ready = report.verified;
            Ok((
                serde_json::to_value(report)
                    .map_err(|_| Error::Storage("cannot encode audit verification".into()))?,
                ready,
            ))
        }
        AuditCommand::Health { archive } => {
            let report = anvilyn_audit::health(policy.root(), archive.as_deref());
            let ready = report.ready;
            Ok((
                serde_json::to_value(report)
                    .map_err(|_| Error::Storage("cannot encode audit health".into()))?,
                ready,
            ))
        }
        AuditCommand::Recover {
            archive,
            expect_sha256,
            allow_write,
        } => {
            if !allow_write {
                return Err(Error::Denied(
                    "explicit owner write consent required".into(),
                ));
            }
            let receipt = anvilyn_audit::recover(policy.root(), archive, expect_sha256)?;
            Ok((
                json!({"schema_version":1,"scope":"owner_audit_recovery","active_reset_recorded":true,"snapshot":receipt,"history_preserved":"private_raw_snapshot","power_loss_durability":"not_attested","automatic_cleanup":false}),
                true,
            ))
        }
    }
}
#[derive(Debug)]
pub struct HealthFailed;
impl std::fmt::Display for HealthFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("audit health not ready")
    }
}
impl std::error::Error for HealthFailed {}
