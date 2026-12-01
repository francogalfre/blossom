use super::{Introduction, Menu, Peek, SessionDetail, ShownRequest};
use crate::state::{NotchState, PanelForm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    Peek(Peek),
    Request(Box<ShownRequest>),
    Detail(Box<SessionDetail>),
    Menu(Menu),
    Introduction(Introduction),
}

impl Panel {
    pub fn open(state: &NotchState) -> Option<Self> {
        let Some(form) = state.panel.as_ref() else {
            return Introduction::project(state).map(Self::Introduction);
        };
        match form {
            PanelForm::Peek => Some(Self::Peek(Peek::project(state))),
            PanelForm::Request => {
                ShownRequest::project(state).map(|request| Self::Request(Box::new(request)))
            }
            PanelForm::Menu => Some(Self::Menu(Menu::project(state))),
            PanelForm::Command(_) => None,
            PanelForm::Detail(session_identifier) => {
                SessionDetail::project(state, session_identifier)
                    .map(|detail| Self::Detail(Box::new(detail)))
            }
        }
    }
}
