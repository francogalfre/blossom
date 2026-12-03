use blossom_application::mode;

use super::detail::SessionDetail;
use super::fresh::ShownNewSession;
use super::inbox::Inbox;
use super::introduction::Introduction;
use super::menu::EarMenu;
use super::peek::Peek;
use super::reply::ShownReply;
use super::request::ShownRequest;
use crate::plugin::PluginPanel;

#[derive(uniffi::Enum)]
pub enum Panel {
    Peek { peek: Peek },
    Request { request: Box<ShownRequest> },
    Inbox { inbox: Inbox },
    Detail { detail: Box<SessionDetail> },
    Menu { menu: EarMenu },
    Introduction { introduction: Introduction },
    Plugin { panel: Box<PluginPanel> },
    Reply { reply: Box<ShownReply> },
    NewSession { form: Box<ShownNewSession> },
}

impl From<mode::Panel> for Panel {
    fn from(panel: mode::Panel) -> Self {
        match panel {
            mode::Panel::Peek(peek) => Self::Peek { peek: peek.into() },
            mode::Panel::Request(request) => Self::Request {
                request: Box::new((*request).into()),
            },
            mode::Panel::Inbox(inbox) => Self::Inbox {
                inbox: inbox.into(),
            },
            mode::Panel::Menu(menu) => Self::Menu { menu: menu.into() },
            mode::Panel::Introduction(introduction) => Self::Introduction {
                introduction: introduction.into(),
            },
            mode::Panel::Detail(detail) => Self::Detail {
                detail: Box::new((*detail).into()),
            },
            mode::Panel::Plugin(panel) => Self::Plugin {
                panel: Box::new((*panel).into()),
            },
            mode::Panel::Reply(reply) => Self::Reply {
                reply: Box::new((*reply).into()),
            },
            mode::Panel::NewSession(form) => Self::NewSession {
                form: Box::new((*form).into()),
            },
        }
    }
}
