use blossom_domain::session::SessionIdentifier;

use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownRenaming {
    pub session_identifier: SessionIdentifier,
    pub title: String,
}

impl ShownRenaming {
    pub fn project(state: &NotchState) -> Option<Self> {
        let renaming = state.renaming.as_ref()?;
        let session = state.session(&renaming.session_identifier)?;
        Some(Self {
            session_identifier: session.identifier.clone(),
            title: session.current_title().cloned().unwrap_or_default(),
        })
    }
}
