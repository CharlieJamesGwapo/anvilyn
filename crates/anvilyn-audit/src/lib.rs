//! Metadata-only invocation audit. Arguments, content and environment are never accepted.
mod health;
mod verification;
use anvilyn_core::{Error, Result};
pub use health::{HealthReport, health, recover};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
pub use verification::{SourceVerification, VerificationReport, verify};

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Started,
    Success,
    Denied,
    Invalid,
    Error,
}
#[derive(Debug, Clone, Serialize)]
pub struct Record {
    pub timestamp_ms: u64,
    pub operation: String,
    pub outcome: Outcome,
    pub duration_ms: u64,
}
// Decode the declared JSON shapes only; derived enum/struct decoding also accepts
// object-valued unit variants and positional arrays, which are not this wire format.
impl<'de> Deserialize<'de> for Outcome {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        match String::deserialize(d)?.as_str() {
            "started" => Ok(Self::Started),
            "success" => Ok(Self::Success),
            "denied" => Ok(Self::Denied),
            "invalid" => Ok(Self::Invalid),
            "error" => Ok(Self::Error),
            _ => Err(serde::de::Error::custom("invalid audit outcome")),
        }
    }
}
impl<'de> Deserialize<'de> for Record {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            timestamp_ms: u64,
            operation: String,
            outcome: Outcome,
            duration_ms: u64,
        }
        struct Object;
        impl<'de> serde::de::Visitor<'de> for Object {
            type Value = Record;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a metadata record object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> std::result::Result<Record, A::Error> {
                let f = Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(Record {
                    timestamp_ms: f.timestamp_ms,
                    operation: f.operation,
                    outcome: f.outcome,
                    duration_ms: f.duration_ms,
                })
            }
        }
        d.deserialize_map(Object)
    }
}
#[derive(Clone)]
pub struct Audit {
    store: anvilyn_storage::Store,
}
impl Audit {
    pub fn open(root: &Path) -> Result<Self> {
        let audit = Self {
            store: anvilyn_storage::Store::open(root)
                .map_err(|_| Error::Storage("cannot open private audit storage".into()))?,
        };
        audit.recent(200)?;
        Ok(audit)
    }
    pub fn record(&self, operation: &str, outcome: Outcome, duration_ms: u64) -> Result<()> {
        let operation = if known(operation) && operation != "audit_recover" {
            operation
        } else {
            "unknown"
        };
        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| Error::Storage("system clock predates epoch".into()))?
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let value = serde_json::to_value(Record {
            timestamp_ms,
            operation: operation.into(),
            outcome,
            duration_ms,
        })
        .map_err(|_| Error::Storage("record serialization failed".into()))?;
        self.store
            .append(&value)
            .map_err(|_| Error::Storage("audit append failed".into()))
    }
    pub fn recent(&self, limit: usize) -> Result<Value> {
        if !(1..=200).contains(&limit) {
            return Err(Error::InvalidInput("audit limit must be 1..200".into()));
        }
        let records = self
            .store
            .recent(limit)
            .map_err(|_| Error::Storage("audit read failed".into()))?;
        let records = records
            .into_iter()
            .map(|value| {
                let record: Record = serde_json::from_value(value)
                    .map_err(|_| Error::Storage("invalid audit schema".into()))?;
                if !known(&record.operation) {
                    return Err(Error::Storage("unrecognized audit operation".into()));
                }
                Ok(record)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(
            serde_json::json!({"records":records,"order":"newest_first","redaction":"metadata_only"}),
        )
    }
}
fn known(name: &str) -> bool {
    anvilyn_core::TOOLS.contains(&name)
        || [
            "runtime_start",
            "runtime_stop",
            "audit_recover",
            "unknown",
            "skills_install",
            "skills_inspect",
            "skills_updates",
        ]
        .contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invocation_outcomes_survive_restart_without_secrets() {
        let d = tempfile::tempdir().unwrap();
        let a = Audit::open(d.path()).unwrap();
        a.record("project_search", Outcome::Success, 4).unwrap();
        a.record("api_key=not-a-real-secret", Outcome::Denied, 2)
            .unwrap();
        let v = Audit::open(d.path()).unwrap().recent(10).unwrap();
        assert_eq!(v["records"][0]["operation"], "unknown");
        assert_eq!(v["records"][1]["outcome"], "success");
        assert!(!v.to_string().contains("not-a-real-secret"));
        assert!(
            !std::fs::read_to_string(d.path().join(".anvilyn/audit.jsonl"))
                .unwrap()
                .contains("api_key")
        );
    }
    #[test]
    fn tampered_records_cannot_echo_secret_fields() {
        let d = tempfile::tempdir().unwrap();
        let a = Audit::open(d.path()).unwrap();
        std::fs::write(d.path().join(".anvilyn/audit.jsonl"),b"{\"timestamp_ms\":1,\"operation\":\"token-secret\",\"outcome\":\"success\",\"duration_ms\":0}\n").unwrap();
        assert!(a.recent(10).is_err());
    }
}
