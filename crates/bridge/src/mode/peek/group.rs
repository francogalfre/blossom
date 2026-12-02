use blossom_application::mode;

use super::entry::PeekEntry;
use crate::mode::limit::PlanLimit;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PeekGroup {
    pub agent: Tile,
    pub session_count: u32,
    pub entries: Vec<PeekEntry>,
    pub limits: Vec<PlanLimit>,
}

impl From<mode::PeekGroup> for PeekGroup {
    fn from(group: mode::PeekGroup) -> Self {
        Self {
            agent: group.agent.into(),
            session_count: u32::try_from(group.session_count).unwrap_or(u32::MAX),
            entries: group.entries.into_iter().map(PeekEntry::from).collect(),
            limits: group.limits.into_iter().map(PlanLimit::from).collect(),
        }
    }
}
