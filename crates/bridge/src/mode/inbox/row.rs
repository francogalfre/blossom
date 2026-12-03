use blossom_application::mode;

use super::{InboxMatter, InboxSubject};
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct InboxRow {
    pub subject: InboxSubject,
    pub agent: Tile,
    pub project: Option<String>,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub is_run: bool,
    pub at_epoch_milliseconds: u64,
    pub is_selected: bool,
    pub matter: InboxMatter,
}

impl From<mode::InboxRow> for InboxRow {
    fn from(row: mode::InboxRow) -> Self {
        Self {
            subject: row.subject.into(),
            agent: row.agent.into(),
            project: row.project,
            title: row.title,
            branch: row.branch,
            is_run: row.is_run,
            at_epoch_milliseconds: row.at.0,
            is_selected: row.is_selected,
            matter: row.matter.into(),
        }
    }
}
