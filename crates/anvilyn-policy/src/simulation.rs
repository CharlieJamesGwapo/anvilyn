//! Bounded capability-gate simulation, not a workflow executor or approval engine.
use crate::{CapabilityDecision, Policy};
use anvilyn_core::{Error, Result, TOOLS};
use serde::{
    Deserialize, Serialize,
    de::{MapAccess, Visitor, value::MapAccessDeserializer},
};
use std::{fmt, marker::PhantomData};

#[derive(Debug, Deserialize)]
#[serde(from = "ObjectOnly<RequestFields>")]
pub struct SimulationRequest {
    pub schema_version: u32,
    pub steps: Vec<SimulationStep>,
}

#[derive(Debug, Deserialize)]
#[serde(from = "ObjectOnly<StepFields>")]
pub struct SimulationStep {
    pub capability: String,
}

// Serde's derived structs accept sequences as well as maps. Require objects at
// both protocol boundaries, then retain the derived unknown/duplicate checks.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestFields {
    schema_version: u32,
    steps: Vec<SimulationStep>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepFields {
    capability: String,
}
struct ObjectOnly<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOnly<T> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = ObjectOnly<T>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(ObjectOnly)
            }
        }
        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}
impl From<ObjectOnly<RequestFields>> for SimulationRequest {
    fn from(value: ObjectOnly<RequestFields>) -> Self {
        Self {
            schema_version: value.0.schema_version,
            steps: value.0.steps,
        }
    }
}
impl From<ObjectOnly<StepFields>> for SimulationStep {
    fn from(value: ObjectOnly<StepFields>) -> Self {
        Self {
            capability: value.0.capability,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SimulationReport {
    pub schema_version: u32,
    pub simulation: bool,
    pub scope: &'static str,
    pub approval_model: &'static str,
    pub approval_granted: bool,
    pub summary: SimulationSummary,
    pub decisions: Vec<SimulatedDecision>,
    pub constraints: SimulationConstraints,
    pub not_assessed: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct SimulationSummary {
    pub allowed: usize,
    pub denied: usize,
    pub approval_required: usize,
}

#[derive(Debug, Serialize)]
pub struct SimulatedDecision {
    pub index: usize,
    /// Only fixed known names are emitted; arbitrary input is never echoed.
    pub capability: Option<&'static str>,
    pub decision: &'static str,
    pub authorization: CapabilityDecision,
    pub missing_permissions: Vec<&'static str>,
    /// Null for unsupported operations; false for current read-only tools.
    pub approval_required: Option<bool>,
    pub remediation: &'static str,
}

#[derive(Debug, Serialize)]
pub struct SimulationConstraints {
    pub read_only: bool,
    pub file_read: bool,
    pub git_inspect: bool,
    pub file_write: bool,
    pub shell_execution: bool,
    pub network_access: bool,
    pub require_before_write: bool,
    pub require_before_execute: bool,
    pub max_depth: usize,
    pub max_entries: usize,
    pub max_file_bytes: u64,
    pub max_results: usize,
    pub exclusion_count: usize,
    pub hard_exclusions_enforced_at_invocation: bool,
}

impl Policy {
    /// Evaluate complete, validated capability requests using the same decision
    /// function as `authorize`. No I/O, tool execution, audit or approval grants.
    /// A simulated allow does not validate arguments/resources or authorize a
    /// later invocation. The caller must bound serialized input before parsing.
    pub fn simulate(&self, request: &SimulationRequest) -> Result<SimulationReport> {
        if request.schema_version != 1
            || request.steps.is_empty()
            || request.steps.len() > 128
            || request.steps.iter().any(|step| {
                step.capability.is_empty()
                    || step.capability.len() > 64
                    || !step
                        .capability
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c == b'_')
            })
        {
            return Err(Error::InvalidInput(
                "invalid bounded simulation request".into(),
            ));
        }
        let decisions: Vec<_> = request.steps.iter().enumerate().map(|(index, step)| {
            let capability = TOOLS.iter().copied().find(|name| *name == step.capability);
            let authorization = self.explain_capability(&step.capability);
            let (missing_permissions, remediation) = match authorization.code {
                "capability_not_granted" => (vec!["capability_grant"], "Review the owner's capability allowlist; simulation never adds grants."),
                "file_read_disabled" => (vec!["file_read"], "Keep reads disabled if intentional; only an owner-reviewed configuration change can alter policy."),
                "git_inspection_disabled" => (vec!["git_inspect"], "Keep Git inspection disabled if intentional; no integration was probed."),
                "unknown_capability" => (vec![], "This operation is outside the supported ceiling; configuration or claimed approval cannot enable it."),
                _ => (vec![], "Capability gate only: resource validation, arguments and mandatory runtime audit remain untested."),
            };
            SimulatedDecision {
                index, capability,
                decision: if authorization.allowed { "allowed" } else { "denied" },
                authorization, missing_permissions,
                approval_required: capability.map(|_| false), remediation,
            }
        }).collect();
        let allowed = decisions.iter().filter(|v| v.authorization.allowed).count();
        let config = self.config();
        Ok(SimulationReport {
            schema_version: 1,
            simulation: true,
            scope: "capability_gate_only",
            approval_model: "not_implemented",
            approval_granted: false,
            summary: SimulationSummary {
                allowed,
                denied: decisions.len() - allowed,
                approval_required: 0,
            },
            decisions,
            constraints: SimulationConstraints {
                read_only: config.filesystem.read_only,
                file_read: config.permissions.file_read,
                git_inspect: config.permissions.git_inspect,
                file_write: config.permissions.file_write,
                shell_execution: config.permissions.shell_execution,
                network_access: config.permissions.network_access,
                require_before_write: config.approval.require_before_write,
                require_before_execute: config.approval.require_before_execute,
                max_depth: config.limits.max_depth,
                max_entries: config.limits.max_entries,
                max_file_bytes: config.limits.max_file_bytes,
                max_results: config.limits.max_results,
                exclusion_count: config.filesystem.excluded.len(),
                hard_exclusions_enforced_at_invocation: true,
            },
            not_assessed: vec![
                "resource_access",
                "tool_arguments",
                "tool_execution",
                "workflow_dependencies",
                "audit_readiness",
                "integration_availability",
                "mcp_connections",
                "human_approval",
            ],
        })
    }
}
