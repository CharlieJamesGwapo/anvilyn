use crate::inputs::*;
use anvilyn_audit::{Audit, Outcome};
use anvilyn_core::{Config, Error, Lifecycle, Result, TOOLS};
use anvilyn_policy::Policy;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{sync::Mutex, time::Instant};

pub struct Runtime {
    pub policy: Policy,
    pub audit: Audit,
    lifecycle: Mutex<Lifecycle>,
}
impl Runtime {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        let policy = Policy::new(&config)?;
        let audit = Audit::open(policy.root())?;
        let mut lifecycle = Lifecycle::new();
        audit.record("runtime_start", Outcome::Success, 0)?;
        lifecycle.mark_ready()?;
        Ok(Self {
            policy,
            audit,
            lifecycle: Mutex::new(lifecycle),
        })
    }
    pub fn health(&self) -> Value {
        match self.lifecycle.lock() {
            Ok(l) => json!({"state":l.health().state,"ready":l.health().ready,"read_only":true,
                "version":env!("CARGO_PKG_VERSION"),"transport":"stdio","modules":["policy","context","skills","audit"]}),
            Err(_) => json!({"state":"unhealthy","ready":false}),
        }
    }
    pub fn shutdown(&self) -> Result<()> {
        let mut l = self
            .lifecycle
            .lock()
            .map_err(|_| Error::Storage("runtime state unavailable".into()))?;
        if !l.health().ready {
            return Ok(());
        }
        let recorded = self.audit.record("runtime_stop", Outcome::Success, 0);
        l.shutdown();
        recorded
    }
    /// Every tool, resource and context prompt enters here. No argument data is logged.
    pub fn invoke(&self, name: &str, args: Value) -> Result<Value> {
        let l = self
            .lifecycle
            .lock()
            .map_err(|_| Error::Storage("runtime state unavailable".into()))?;
        if !l.health().ready {
            return Err(Error::Denied("runtime is stopped".into()));
        }
        self.audit.record(name, Outcome::Started, 0)?;
        let start = Instant::now();
        let result = (|| {
            self.policy.authorize(name)?;
            if !args.is_object() || args.to_string().len() > 8192 {
                return Err(Error::InvalidInput(
                    "arguments must be an object of at most 8192 bytes".into(),
                ));
            }
            self.dispatch(name, args)
        })();
        let outcome = match &result {
            Ok(_) => Outcome::Success,
            Err(Error::Denied(_)) => Outcome::Denied,
            Err(Error::InvalidInput(_)) => Outcome::Invalid,
            Err(_) => Outcome::Error,
        };
        self.audit.record(
            name,
            outcome,
            start.elapsed().as_millis().min(u64::MAX as u128) as u64,
        )?;
        result
    }
    fn dispatch(&self, name: &str, args: Value) -> Result<Value> {
        match name {
            "project_inspect" => {
                let _: Empty = parse(args)?;
                anvilyn_context::inspect(&self.policy)
            }
            "project_tree" => {
                let p: Tree = parse(args)?;
                anvilyn_context::tree(&self.policy, &p.path, p.depth)
            }
            "project_search" => {
                let p: Search = parse(args)?;
                anvilyn_context::search(&self.policy, &p.path, &p.query, p.limit)
            }
            "project_context" => {
                let _: Empty = parse(args)?;
                anvilyn_context::context(&self.policy)
            }
            "git_inspect" => {
                let _: Empty = parse(args)?;
                anvilyn_context::git_inspect(&self.policy)
            }
            "skills_list" => {
                let _: Empty = parse(args)?;
                anvilyn_skills::list(&self.policy)
            }
            "skills_validate" => {
                let _: Empty = parse(args)?;
                anvilyn_skills::validate(&self.policy)
            }
            "audit_recent" => {
                let p: Recent = parse(args)?;
                if p.limit > self.policy.config().limits.max_results {
                    return Err(Error::InvalidInput(
                        "audit limit exceeds configured maximum".into(),
                    ));
                }
                self.audit.recent(p.limit)
            }
            "capabilities_list" => {
                let _: Empty = parse(args)?;
                Ok(
                    json!({"capabilities":TOOLS.iter().map(|n|self.capability(n)).collect::<Vec<_>>(),"mutations_available":false}),
                )
            }
            "capabilities_inspect" => {
                let p: Capability = parse(args)?;
                if !TOOLS.contains(&p.name.as_str()) {
                    return Err(Error::InvalidInput("unknown capability".into()));
                }
                Ok(self.capability(&p.name))
            }
            _ => Err(Error::InvalidInput("unknown tool".into())),
        }
    }
    fn capability(&self, name: &str) -> Value {
        json!({"name":name,"allowed":self.policy.authorize(name).is_ok(),"read_only":true,"approval_required":false})
    }
}
fn parse<T: DeserializeOwned>(value: Value) -> Result<T> {
    serde_json::from_value(value)
        .map_err(|_| Error::InvalidInput("parameters do not match the tool schema".into()))
}
