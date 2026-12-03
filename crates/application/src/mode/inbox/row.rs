use blossom_domain::agent::AgentIdentity;
use blossom_domain::session::{Changes, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::InboxMatter;
use crate::inbox::{self, InboxItem};
use crate::mode::CurrentStage;
use crate::state::{InboxSubject, NotchState, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxRow {
    pub subject: InboxSubject,
    pub agent: AgentIdentity,
    pub project: Option<String>,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub is_run: bool,
    pub at: EpochMilliseconds,
    pub is_selected: bool,
    pub matter: InboxMatter,
}

impl InboxRow {
    pub fn project(
        state: &NotchState,
        pending: &[PendingRequest],
        item: &InboxItem,
    ) -> Option<Self> {
        let session = state.session(&item.session_identifier)?;
        let matter = match &item.subject {
            InboxSubject::Request(request_identifier) => {
                let request = state
                    .requests
                    .iter()
                    .find(|request| &request.identifier == request_identifier)?;
                InboxMatter::Request {
                    request: Box::new(
                        pending
                            .iter()
                            .find(|shown| &shown.identifier == request_identifier)?
                            .clone(),
                    ),
                    answers_in_place: inbox::answers_in_place(request),
                }
            }
            InboxSubject::Session(_) => match session.status {
                SessionStatus::Waiting => InboxMatter::Waiting {
                    reason: session.reason.clone(),
                },
                SessionStatus::Completed => InboxMatter::Done {
                    uncommitted_files: session.changes.as_ref().map_or(0, Changes::file_count),
                    commits: session
                        .changes
                        .as_ref()
                        .and_then(Changes::commits)
                        .unwrap_or(0),
                },
                SessionStatus::Failed => InboxMatter::Failed {
                    reason: session.reason.clone(),
                    stage: CurrentStage::stopped(session),
                },
                SessionStatus::Working => return None,
            },
        };

        Some(Self {
            subject: item.subject.clone(),
            agent: state.agent_of(session)?.clone(),
            project: session.project.clone(),
            title: session.current_title().cloned(),
            branch: session.branch.clone(),
            is_run: !session.stages.is_empty(),
            at: item.at,
            is_selected: state.inbox_selection.as_ref() == Some(&item.subject),
            matter,
        })
    }
}
