use blossom_application::mode;

use super::progress::SessionProgress;
use crate::stage::CurrentStage;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct LiveSession {
    pub agent: Tile,
    pub spoken_activity: Option<String>,
    pub progress: Option<SessionProgress>,
    pub since_epoch_milliseconds: u64,
    pub stage: Option<CurrentStage>,
    pub others_working: u32,
}

impl From<mode::LiveSession> for LiveSession {
    fn from(session: mode::LiveSession) -> Self {
        Self {
            agent: session.agent.into(),
            spoken_activity: session.spoken_activity,
            progress: session.progress.map(SessionProgress::from),
            since_epoch_milliseconds: session.since.0,
            stage: session.stage.map(CurrentStage::from),
            others_working: u32::try_from(session.others_working).unwrap_or(u32::MAX),
        }
    }
}
