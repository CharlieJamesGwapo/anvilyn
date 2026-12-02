use crate::{Error, Result};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Starting,
    Ready,
    Stopped,
}

#[derive(Clone, Debug, Serialize)]
pub struct Health {
    pub state: State,
    pub ready: bool,
    pub read_only: bool,
    pub version: &'static str,
}

#[derive(Debug)]
pub struct Lifecycle {
    state: State,
}
impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}
impl Lifecycle {
    pub fn new() -> Self {
        Self {
            state: State::Starting,
        }
    }
    pub fn mark_ready(&mut self) -> Result<()> {
        if self.state != State::Starting {
            return Err(Error::InvalidInput("runtime can initialize once".into()));
        }
        self.state = State::Ready;
        Ok(())
    }
    /// Idempotent; the runtime owns no background tasks at this level.
    pub fn shutdown(&mut self) {
        self.state = State::Stopped;
    }
    pub fn health(&self) -> Health {
        Health {
            state: self.state,
            ready: self.state == State::Ready,
            read_only: true,
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}
