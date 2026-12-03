use std::time::Duration;

use blossom_domain::session::SessionIdentifier;

use super::{ShownLimit, ToastContent};
use crate::acting::changes::can_reply;
use crate::state::{NotchState, ToastIdentifier, ToastKind, ToastSubject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownToast {
    pub identifier: ToastIdentifier,
    pub arrival: ToastIdentifier,
    pub kind: ToastKind,
    pub hold: Duration,
    pub is_held: bool,
    pub content: ToastContent,
    pub reply: Option<SessionIdentifier>,
}

impl ShownToast {
    pub fn first(state: &NotchState) -> Option<Self> {
        let toast = state.toasts.first()?;
        let content = match &toast.subject {
            ToastSubject::Session(session_identifier) => {
                let session = state.session(session_identifier)?;
                let failed_stage = session
                    .failed_stage()
                    .filter(|_| toast.kind == ToastKind::Failed)
                    .map(|(_, stage)| stage.name.clone());
                ToastContent::Session {
                    agent: state.agent_of(session)?.clone(),
                    line: session.reason.clone().or_else(|| session.name()),
                    stage: failed_stage,
                    is_run: !session.stages.is_empty(),
                    worked: toast.worked,
                }
            }
            ToastSubject::Alert { plugin, alert } => {
                let description = state.plugins.description(plugin)?;
                ToastContent::Alert {
                    plugin: plugin.clone(),
                    display_name: description.display_name.clone(),
                    logo: description.logo.clone(),
                    alert: alert.clone(),
                }
            }
            ToastSubject::Limit {
                agent_identifier,
                window,
            } => ToastContent::Limit {
                agent: state
                    .agents
                    .iter()
                    .find(|agent| &agent.identifier == agent_identifier)?
                    .clone(),
                limit: ShownLimit::shown(state, window.clone()),
            },
            ToastSubject::Automation => ToastContent::Automation,
        };

        let reply = match &toast.subject {
            ToastSubject::Session(session_identifier)
                if toast.kind == ToastKind::Done && can_reply(state, session_identifier) =>
            {
                Some(session_identifier.clone())
            }
            _ => None,
        };

        Some(Self {
            identifier: toast.identifier,
            arrival: toast.arrival,
            kind: toast.kind,
            hold: toast.kind.hold(),
            is_held: state.is_pointer_over_the_toast,
            content,
            reply,
        })
    }
}
