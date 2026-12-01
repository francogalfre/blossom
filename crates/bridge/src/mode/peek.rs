use blossom_application::mode;
use blossom_domain::priority::Priority;

use crate::ear::Badge;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Peek {
    pub groups: Vec<PeekGroup>,
}

#[derive(uniffi::Record)]
pub struct PeekGroup {
    pub agent: Tile,
    pub rows: Vec<SessionRow>,
}

#[derive(uniffi::Record)]
pub struct SessionRow {
    pub identifier: String,
    pub title: Option<String>,
    pub badge: Option<Badge>,
    pub reason: Option<String>,
    pub since_epoch_milliseconds: u64,
    pub is_selected: bool,
}

impl From<mode::Peek> for Peek {
    fn from(peek: mode::Peek) -> Self {
        Self {
            groups: peek.groups.into_iter().map(PeekGroup::from).collect(),
        }
    }
}

impl From<mode::PeekGroup> for PeekGroup {
    fn from(group: mode::PeekGroup) -> Self {
        Self {
            agent: group.agent.into(),
            rows: group.rows.into_iter().map(SessionRow::from).collect(),
        }
    }
}

impl From<mode::SessionRow> for SessionRow {
    fn from(row: mode::SessionRow) -> Self {
        Self {
            identifier: row.identifier.0,
            title: row.title,
            badge: Badge::for_priority(row.priority),
            reason: (row.priority >= Priority::Failed)
                .then_some(row.reason)
                .flatten(),
            since_epoch_milliseconds: row.since.0,
            is_selected: row.is_selected,
        }
    }
}
