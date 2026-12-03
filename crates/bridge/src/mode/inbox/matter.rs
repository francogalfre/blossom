use blossom_application::mode;

use crate::request::PendingRequest;
use crate::stage::CurrentStage;

#[derive(uniffi::Enum)]
pub enum InboxMatter {
    Request {
        request: Box<PendingRequest>,
        answers_in_place: bool,
    },
    Waiting {
        reason: Option<String>,
    },
    Done {
        uncommitted_files: u32,
        commits: u32,
    },
    Failed {
        reason: Option<String>,
        stage: Option<CurrentStage>,
    },
}

impl From<mode::InboxMatter> for InboxMatter {
    fn from(matter: mode::InboxMatter) -> Self {
        match matter {
            mode::InboxMatter::Request {
                request,
                answers_in_place,
            } => Self::Request {
                request: Box::new((*request).into()),
                answers_in_place,
            },
            mode::InboxMatter::Waiting { reason } => Self::Waiting { reason },
            mode::InboxMatter::Done {
                uncommitted_files,
                commits,
            } => Self::Done {
                uncommitted_files,
                commits,
            },
            mode::InboxMatter::Failed { reason, stage } => Self::Failed {
                reason,
                stage: stage.map(CurrentStage::from),
            },
        }
    }
}
