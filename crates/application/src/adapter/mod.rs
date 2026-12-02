mod activity;
pub(crate) mod changes;
mod identifier;
mod launch;
pub(crate) mod limits;
mod number;
mod ownership;
mod reason;
mod status;
mod summary;
#[cfg(test)]
mod tests;

pub use activity::AdapterActivity;
pub use identifier::AdapterIdentifier;
pub use launch::{Launch, has_a_process, launches};
pub use limits::MOST_AGENTS;
pub use number::LaunchNumber;
pub(crate) use ownership::owned_by;
pub use reason::StopReason;
pub use status::AdapterStatus;
pub use summary::AdapterSummary;

use std::path::Path;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::configuration::{AdapterCommand, AdapterOrigin, ConfiguredAdapter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub identifier: AdapterIdentifier,
    pub command: AdapterCommand,
    pub origin: AdapterOrigin,
    pub status: AdapterStatus,
    pub display_name: Option<String>,
    pub agent_identifiers: Vec<AgentIdentifier>,
    pub session_identifiers: Vec<SessionIdentifier>,
}

impl Adapter {
    pub fn new(number: u64, configured: ConfiguredAdapter) -> Self {
        Self {
            identifier: AdapterIdentifier(number.to_string()),
            command: configured.command,
            origin: configured.origin,
            status: if configured.is_enabled {
                AdapterStatus::Starting
            } else {
                AdapterStatus::Off
            },
            display_name: None,
            agent_identifiers: Vec::new(),
            session_identifiers: Vec::new(),
        }
    }

    pub fn name(&self) -> String {
        if let Some(display_name) = &self.display_name {
            return display_name.clone();
        }
        match self.origin {
            AdapterOrigin::Included(included) => included.display_name().to_owned(),
            AdapterOrigin::Own => Path::new(&self.command.program)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&self.command.program)
                .to_owned(),
        }
    }

    pub fn configured(&self) -> ConfiguredAdapter {
        ConfiguredAdapter {
            command: self.command.clone(),
            is_enabled: self.status != AdapterStatus::Off,
            origin: self.origin,
        }
    }
}
