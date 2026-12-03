mod activity;
mod origin;
mod reason;
#[cfg(test)]
mod tests;

pub(crate) use reason::StopReason;

use activity::AdapterActivity;
use blossom_application::adapter::AdapterSummary;
use origin::AdapterOrigin;

use crate::acting::ActingAgent;
use crate::connection::AgentConnection;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Adapter {
    pub identifier: String,
    pub name: String,
    pub command_line: String,
    pub origin: AdapterOrigin,
    pub tile: Option<Tile>,
    pub activity: AdapterActivity,
    pub is_on: bool,
    pub can_be_removed: bool,
    pub can_be_disconnected: bool,
    pub connection: Option<AgentConnection>,
    pub is_working: bool,
    #[uniffi(default = [])]
    pub acting: Vec<ActingAgent>,
}

impl From<AdapterSummary> for Adapter {
    fn from(summary: AdapterSummary) -> Self {
        Self {
            identifier: summary.identifier.0,
            name: summary.name,
            command_line: summary.command_line,
            origin: AdapterOrigin::of(summary.origin, summary.version),
            tile: summary.agent.map(Tile::from),
            activity: summary.activity.into(),
            is_on: summary.is_on,
            can_be_removed: summary.can_be_removed,
            can_be_disconnected: summary.can_be_disconnected,
            connection: summary.connection.map(AgentConnection::from),
            is_working: summary.is_working,
            acting: summary.acting.into_iter().map(ActingAgent::from).collect(),
        }
    }
}
