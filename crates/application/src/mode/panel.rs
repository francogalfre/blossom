use blossom_domain::address::WebAddress;
use blossom_domain::session::{SessionIdentifier, Stage};

use super::ShownRequest;
use crate::state::{NotchState, PanelForm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    Peek,
    Request(Box<ShownRequest>),
    Detail {
        session_identifier: SessionIdentifier,
        stages: Vec<Stage>,
        web_address: Option<WebAddress>,
    },
}

impl Panel {
    pub fn open(state: &NotchState) -> Option<Self> {
        match state.panel.as_ref()? {
            PanelForm::Peek => Some(Self::Peek),
            PanelForm::Request => {
                ShownRequest::project(state).map(|request| Self::Request(Box::new(request)))
            }
            PanelForm::Detail(session_identifier) => {
                state
                    .session(session_identifier)
                    .map(|session| Self::Detail {
                        session_identifier: session.identifier.clone(),
                        stages: session.stages.clone(),
                        web_address: session.web_address.clone(),
                    })
            }
        }
    }
}
