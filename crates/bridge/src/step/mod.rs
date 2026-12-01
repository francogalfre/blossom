mod status;

use status::StepStatus;

use blossom_domain::session;

#[derive(uniffi::Record)]
pub struct Step {
    pub content: String,
    pub status: StepStatus,
    pub began_at_epoch_milliseconds: Option<u64>,
    pub ended_at_epoch_milliseconds: Option<u64>,
}

impl From<session::Step> for Step {
    fn from(step: session::Step) -> Self {
        Self {
            content: step.content,
            status: step.status.into(),
            began_at_epoch_milliseconds: step.began_at.map(|moment| moment.0),
            ended_at_epoch_milliseconds: step.ended_at.map(|moment| moment.0),
        }
    }
}
