mod activity;
mod reason;
#[cfg(test)]
mod tests;

pub(crate) use reason::StopReason;

use activity::AdapterActivity;
use blossom_application::adapter::AdapterSummary;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Adapter {
    pub identifier: String,
    pub name: String,
    pub command_line: String,
    pub tile: Option<Tile>,
    pub activity: AdapterActivity,
    pub is_on: bool,
    pub can_be_removed: bool,
}

impl From<AdapterSummary> for Adapter {
    fn from(summary: AdapterSummary) -> Self {
        Self {
            identifier: summary.identifier.0,
            name: summary.name,
            command_line: summary.command_line,
            tile: summary.agent.map(Tile::from),
            activity: summary.activity.into(),
            is_on: summary.is_on,
            can_be_removed: summary.can_be_removed,
        }
    }
}
