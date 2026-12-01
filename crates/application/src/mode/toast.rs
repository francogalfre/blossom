use blossom_domain::agent::AgentIdentity;

use crate::state::{NotchState, ToastIdentifier, ToastKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownToast {
    pub identifier: ToastIdentifier,
    pub agent: AgentIdentity,
    pub kind: ToastKind,
    pub stage: Option<String>,
}

impl ShownToast {
    pub fn first(state: &NotchState) -> Option<Self> {
        let toast = state.toasts.first()?;
        let session = state.session(&toast.session_identifier)?;
        let failed_stage = session
            .failed_stage()
            .filter(|_| toast.kind == ToastKind::Failed);

        Some(Self {
            identifier: toast.identifier,
            agent: state.agent_of(session)?.clone(),
            kind: toast.kind,
            stage: failed_stage.map(|stage| stage.name.clone()),
        })
    }
}
