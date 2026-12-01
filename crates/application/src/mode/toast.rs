use blossom_domain::agent::AgentIdentity;

use crate::state::{NotchState, ToastIdentifier, ToastKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownToast {
    pub identifier: ToastIdentifier,
    pub agent: AgentIdentity,
    pub kind: ToastKind,
    pub line: Option<String>,
    pub stage: Option<String>,
    pub is_run: bool,
}

impl ShownToast {
    pub fn first(state: &NotchState) -> Option<Self> {
        let toast = state.toasts.first()?;
        let session = state.session(&toast.session_identifier)?;
        let failed_stage = session
            .failed_stage()
            .filter(|_| toast.kind == ToastKind::Failed)
            .map(|(_, stage)| stage.name.clone());

        Some(Self {
            identifier: toast.identifier,
            agent: state.agent_of(session)?.clone(),
            kind: toast.kind,
            line: session.reason.clone().or_else(|| session.title.clone()),
            stage: failed_stage,
            is_run: !session.stages.is_empty(),
        })
    }
}
