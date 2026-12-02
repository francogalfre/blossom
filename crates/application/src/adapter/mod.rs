mod activity;
pub(crate) mod changes;
mod identifier;
mod launch;
pub(crate) mod limits;
mod number;
mod origin;
mod ownership;
pub(crate) mod packaged;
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
pub use origin::AdapterOrigin;
pub(crate) use ownership::owned_by;
pub use reason::StopReason;
pub use status::AdapterStatus;
pub use summary::AdapterSummary;

use std::path::Path;

use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::configuration::{AdapterSource, ConfiguredAdapter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub identifier: AdapterIdentifier,
    pub source: AdapterSource,
    pub status: AdapterStatus,
    pub generation: u64,
    pub display_name: Option<String>,
    pub agent_identifiers: Vec<AgentIdentifier>,
    pub session_identifiers: Vec<SessionIdentifier>,
    pub acting_agents: Vec<AgentIdentifier>,
}

impl Adapter {
    pub fn new(number: u64, configured: ConfiguredAdapter) -> Self {
        let identifier = AdapterIdentifier(number.to_string());
        let acting_agents = configured
            .acting_agents
            .iter()
            .map(|agent| AgentIdentifier(format!("{}/{}", identifier.0, agent.0)))
            .collect();
        Self {
            identifier,
            source: configured.source,
            status: if configured.is_enabled {
                AdapterStatus::Starting
            } else {
                AdapterStatus::Off
            },
            generation: 0,
            display_name: None,
            agent_identifiers: Vec::new(),
            session_identifiers: Vec::new(),
            acting_agents,
        }
    }

    pub fn origin(&self) -> AdapterOrigin {
        AdapterOrigin::of(&self.source)
    }

    pub fn name(&self) -> String {
        if let Some(display_name) = &self.display_name {
            return display_name.clone();
        }
        match (&self.source, self.origin()) {
            (_, AdapterOrigin::Included(included)) => included.display_name().to_owned(),
            (AdapterSource::Package { identifier, .. }, _) => identifier.0.clone(),
            (AdapterSource::Command(command), _) => Path::new(&command.program)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&command.program)
                .to_owned(),
        }
    }

    pub fn configured(&self) -> ConfiguredAdapter {
        let prefix = format!("{}/", self.identifier.0);
        ConfiguredAdapter {
            source: self.source.clone(),
            is_enabled: self.status != AdapterStatus::Off,
            acting_agents: self
                .acting_agents
                .iter()
                .filter_map(|agent| agent.0.strip_prefix(&prefix))
                .map(|agent| AgentIdentifier(agent.to_owned()))
                .collect(),
        }
    }
}
