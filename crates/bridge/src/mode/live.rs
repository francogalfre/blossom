use blossom_application::mode;

use super::progress::SessionProgress;
use crate::stage::CurrentStage;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct LiveSession {
    pub agent: Tile,
    pub activity: Option<String>,
    pub progress: Option<SessionProgress>,
    pub since_epoch_milliseconds: u64,
    pub stage: Option<CurrentStage>,
}

impl From<mode::LiveSession> for LiveSession {
    fn from(session: mode::LiveSession) -> Self {
        Self {
            agent: session.agent.into(),
            activity: session.activity,
            progress: session.progress.map(SessionProgress::from),
            since_epoch_milliseconds: session.since.0,
            stage: session.stage.map(CurrentStage::from),
        }
    }
}
