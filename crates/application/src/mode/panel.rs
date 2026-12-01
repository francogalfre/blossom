use blossom_domain::session::SessionIdentifier;

use super::{Peek, ShownRequest};
use crate::state::{NotchState, PanelForm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    Peek(Peek),
    Request(Box<ShownRequest>),
    Detail(SessionIdentifier),
}

impl Panel {
    pub fn open(state: &NotchState) -> Option<Self> {
        match state.panel.as_ref()? {
            PanelForm::Peek => Some(Self::Peek(Peek::project(state))),
            PanelForm::Request => {
                ShownRequest::project(state).map(|request| Self::Request(Box::new(request)))
            }
            PanelForm::Detail(session_identifier) => Some(Self::Detail(session_identifier.clone())),
        }
    }
}
