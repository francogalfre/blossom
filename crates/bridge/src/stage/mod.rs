mod current;
mod status;

pub use current::CurrentStage;
pub(crate) use status::StageStatus;

use blossom_domain::session;

#[derive(uniffi::Record)]
pub struct Stage {
    pub name: String,
    pub status: StageStatus,
}

impl From<session::Stage> for Stage {
    fn from(stage: session::Stage) -> Self {
        Self {
            name: stage.name,
            status: stage.status.into(),
        }
    }
}
