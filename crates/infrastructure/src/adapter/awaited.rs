use blossom_application::acting::{ActionAnswer, ActionIdentifier, Refusal};
use blossom_application::event::Event;
use blossom_application::limits::LimitsReading;
use blossom_domain::agent::AgentIdentifier;
use blossom_domain::session::SessionIdentifier;
use blossom_protocol::acting::{
    CloseSessionResult, NewSessionResult, PromptResult, SessionRefusal,
};
use blossom_protocol::changes::ChangesResult;
use blossom_protocol::envelope::{Failure, Response};
use blossom_protocol::limits::LimitsResult;

use super::changed::changes_of;
use super::host::now;
use super::translation::reading;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AwaitedCall {
    Start(ActionIdentifier),
    Prompt(ActionIdentifier),
    Close(ActionIdentifier),
    Limits(AgentIdentifier),
    Changes(SessionIdentifier),
}

impl AwaitedCall {
    pub(super) fn answered_by(self, line: &str) -> Event {
        let (action_identifier, answer) = match self {
            Self::Limits(agent_identifier) => {
                return Event::LimitsRead {
                    agent_identifier,
                    reading: serde_json::from_str::<Response<LimitsResult>>(line)
                        .map_or(LimitsReading::Failed, |response| reading(response.result)),
                    at: now(),
                };
            }
            Self::Changes(session_identifier) => {
                return Event::ChangesRead {
                    session_identifier,
                    changes: serde_json::from_str::<Response<ChangesResult>>(line)
                        .ok()
                        .and_then(|response| changes_of(response.result)),
                };
            }
            Self::Start(action_identifier) => (
                action_identifier,
                serde_json::from_str::<Response<NewSessionResult>>(line).map(|response| {
                    ActionAnswer::Started(SessionIdentifier(response.result.session_identifier))
                }),
            ),
            Self::Prompt(action_identifier) => (
                action_identifier,
                serde_json::from_str::<Response<PromptResult>>(line).map(|_| ActionAnswer::Ended),
            ),
            Self::Close(action_identifier) => (
                action_identifier,
                serde_json::from_str::<Response<CloseSessionResult>>(line)
                    .map(|_| ActionAnswer::Closed),
            ),
        };
        let answer = answer.unwrap_or_else(|_| {
            let refusal =
                serde_json::from_str::<Failure>(line).map_or(Refusal::Refused, |failure| {
                    match SessionRefusal::of(failure.error.code) {
                        SessionRefusal::Unable => Refusal::Unable,
                        SessionRefusal::Unknown => Refusal::Unknown,
                        SessionRefusal::Held => Refusal::Held,
                        SessionRefusal::Other => Refusal::Refused,
                    }
                });
            ActionAnswer::Refused(refusal)
        });
        Event::ActionAnswered {
            action_identifier,
            answer,
        }
    }

    pub(super) fn given_up(self) -> Event {
        match self {
            Self::Start(action_identifier)
            | Self::Prompt(action_identifier)
            | Self::Close(action_identifier) => Event::ActionAnswered {
                action_identifier,
                answer: ActionAnswer::Refused(Refusal::Unanswered),
            },
            Self::Limits(agent_identifier) => Event::LimitsRead {
                agent_identifier,
                reading: LimitsReading::Failed,
                at: now(),
            },
            Self::Changes(session_identifier) => Event::ChangesRead {
                session_identifier,
                changes: None,
            },
        }
    }
}
