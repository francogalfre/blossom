use super::{Inbox, Introduction, Menu, Peek, SessionDetail, ShownPluginPanel, ShownRequest};
use crate::state::{NotchState, PanelForm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    Peek(Peek),
    Request(Box<ShownRequest>),
    Inbox(Inbox),
    Detail(Box<SessionDetail>),
    Menu(Menu),
    Introduction(Introduction),
    Plugin(Box<ShownPluginPanel>),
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
            PanelForm::Inbox => Inbox::project(state).map(Self::Inbox),
            PanelForm::Menu => Some(Self::Menu(Menu::project(state))),
            PanelForm::Command(_) => None,
            PanelForm::Detail(session_identifier) => {
                SessionDetail::project(state, session_identifier)
                    .map(|detail| Self::Detail(Box::new(detail)))
            }
            PanelForm::Plugin(plugin_identifier) => {
                ShownPluginPanel::project(state, plugin_identifier)
                    .map(|panel| Self::Plugin(Box::new(panel)))
            }
        }
    }
}
