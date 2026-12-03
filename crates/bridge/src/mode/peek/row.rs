use blossom_application::mode;

use super::activity::ActivityLine;
use crate::ear::Badge;
use crate::mode::progress::SessionProgress;
use crate::stage::{CurrentStage, Stage};

#[derive(uniffi::Record)]
pub struct SessionRow {
    pub identifier: String,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub badge: Option<Badge>,
    pub reason: Option<String>,
    #[uniffi(default = None)]
    pub activity: Option<ActivityLine>,
    pub since_epoch_milliseconds: u64,
    pub progress: Option<SessionProgress>,
    pub subagents: Option<u32>,
    pub stages: Vec<Stage>,
    pub stage: Option<CurrentStage>,
    pub is_selected: bool,
}

impl From<mode::SessionRow> for SessionRow {
    fn from(row: mode::SessionRow) -> Self {
        Self {
            identifier: row.identifier.0,
            title: row.title,
            branch: row.branch,
            badge: Badge::for_priority(row.priority),
            reason: row.reason,
            activity: row.activity.map(ActivityLine::from),
            since_epoch_milliseconds: row.since.0,
            progress: row.progress.map(SessionProgress::from),
            subagents: row.subagents,
            stages: row.stages.into_iter().map(Stage::from).collect(),
            stage: row.stage.map(CurrentStage::from),
            is_selected: row.is_selected,
        }
    }
}
