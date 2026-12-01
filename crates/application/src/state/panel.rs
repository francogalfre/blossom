use blossom_domain::session::SessionIdentifier;

use crate::command::CommandSearch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelForm {
    Peek,
    Request,
    Detail(SessionIdentifier),
    Menu,
    Command(CommandSearch),
}
