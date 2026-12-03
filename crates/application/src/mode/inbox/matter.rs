use crate::mode::CurrentStage;
use crate::state::PendingRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxMatter {
    Request {
        request: Box<PendingRequest>,
        answers_in_place: bool,
    },
    Waiting {
        reason: Option<String>,
    },
    Done,
    Failed {
        reason: Option<String>,
        stage: Option<CurrentStage>,
    },
}
