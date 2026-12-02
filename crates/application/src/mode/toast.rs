use std::time::Duration;

use blossom_domain::agent::AgentIdentity;

use super::ShownLimit;
use crate::state::{NotchState, ToastIdentifier, ToastKind, ToastSubject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownToast {
    pub identifier: ToastIdentifier,
    pub arrival: ToastIdentifier,
    pub agent: AgentIdentity,
    pub kind: ToastKind,
    pub line: Option<String>,
    pub stage: Option<String>,
    pub is_run: bool,
    pub hold: Duration,
    pub is_held: bool,
    pub worked: Option<Duration>,
    pub limit: Option<ShownLimit>,
}

impl ShownToast {
    pub fn first(state: &NotchState) -> Option<Self> {
        let toast = state.toasts.first()?;
        let session_identifier = match &toast.subject {
            ToastSubject::Session(session_identifier) => session_identifier,
            ToastSubject::Limit {
                agent_identifier,
                window,
            } => {
                return Some(Self {
                    identifier: toast.identifier,
                    arrival: toast.arrival,
                    agent: state
                        .agents
                        .iter()
                        .find(|agent| &agent.identifier == agent_identifier)?
                        .clone(),
                    kind: toast.kind,
                    line: None,
                    stage: None,
                    is_run: false,
                    hold: toast.kind.hold(),
                    is_held: state.is_pointer_over_the_toast,
                    worked: None,
                    limit: Some(ShownLimit::shown(state, window.clone())),
                });
            }
        };
        let session = state.session(session_identifier)?;
        let failed_stage = session
            .failed_stage()
            .filter(|_| toast.kind == ToastKind::Failed)
            .map(|(_, stage)| stage.name.clone());

        Some(Self {
            identifier: toast.identifier,
            arrival: toast.arrival,
            agent: state.agent_of(session)?.clone(),
            kind: toast.kind,
            line: session.reason.clone().or_else(|| session.name()),
            stage: failed_stage,
            is_run: !session.stages.is_empty(),
            hold: toast.kind.hold(),
            is_held: state.is_pointer_over_the_toast,
            worked: toast.worked,
            limit: None,
        })
    }
}
