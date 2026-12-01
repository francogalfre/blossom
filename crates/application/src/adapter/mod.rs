pub(crate) mod changes;
mod identifier;
mod launch;
mod reason;
mod status;
mod summary;
#[cfg(test)]
mod tests;

pub use identifier::AdapterIdentifier;
pub use launch::{Launch, launches};
pub use reason::StopReason;
pub use status::AdapterStatus;
pub use summary::{AdapterActivity, AdapterSummary};

use blossom_domain::agent::AgentIdentifier;

use crate::configuration::{AdapterCommand, ConfiguredAdapter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub identifier: AdapterIdentifier,
    pub command: AdapterCommand,
    pub status: AdapterStatus,
    pub display_name: Option<String>,
    pub agent_identifiers: Vec<AgentIdentifier>,
}

impl Adapter {
    pub fn new(number: u64, configured: ConfiguredAdapter) -> Self {
        Self {
            identifier: AdapterIdentifier(number.to_string()),
            command: configured.command,
            status: if configured.is_enabled {
                AdapterStatus::Starting
            } else {
                AdapterStatus::Off
            },
            display_name: None,
            agent_identifiers: Vec::new(),
        }
    }

    pub fn configured(&self) -> ConfiguredAdapter {
        ConfiguredAdapter {
            command: self.command.clone(),
            is_enabled: self.status != AdapterStatus::Off,
        }
    }
}
