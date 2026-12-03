use blossom_domain::session::SessionIdentifier;

use crate::command::CommandSearch;
use crate::fresh::NewSessionForm;
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelForm {
    Peek,
    Request,
    Inbox,
    Detail(SessionIdentifier),
    Menu,
    Command(CommandSearch),
    Plugin(PluginIdentifier),
    Reply(SessionIdentifier),
    NewSession(Box<NewSessionForm>),
}
