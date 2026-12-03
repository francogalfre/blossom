mod search;

pub use search::CommandSearch;

use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::plugin::{CommandIdentifier, PluginIdentifier, PluginIntent};
use crate::project::Project;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    OpenInbox,
    ShowRequest(RequestIdentifier),
    OpenSession(SessionIdentifier),
    ToggleProject(Project),
    AskPlugin {
        plugin: PluginIdentifier,
        command: CommandIdentifier,
    },
    OpenPluginPanel(PluginIdentifier),
    NewSession,
    DismissFinishedSessions,
    OpenSettings,
    HideUntilNeeded,
    Quit,
}

impl Command {
    pub fn plugin_intent(&self) -> Option<PluginIntent> {
        match self {
            Self::AskPlugin { plugin, command } => Some(PluginIntent::RunCommand {
                plugin: plugin.clone(),
                command: command.clone(),
            }),
            Self::OpenPluginPanel(plugin) => Some(PluginIntent::OpenPanel(plugin.clone())),
            Self::OpenInbox
            | Self::ShowRequest(_)
            | Self::OpenSession(_)
            | Self::ToggleProject(_)
            | Self::NewSession
            | Self::DismissFinishedSessions
            | Self::OpenSettings
            | Self::HideUntilNeeded
            | Self::Quit => None,
        }
    }
}
