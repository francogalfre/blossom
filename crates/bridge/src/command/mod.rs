use blossom_application::command;
use blossom_application::plugin::{CommandIdentifier, PluginIdentifier};
use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

use crate::project::Project;

#[derive(uniffi::Enum)]
pub enum Command {
    OpenInbox,
    ShowRequest {
        request_identifier: String,
    },
    OpenSession {
        session_identifier: String,
    },
    ToggleProject {
        project: Project,
    },
    AskPlugin {
        plugin_identifier: String,
        command_identifier: String,
    },
    OpenPluginPanel {
        plugin_identifier: String,
    },
    NewSession,
    DismissFinishedSessions,
    OpenSettings,
    HideUntilNeeded,
    Quit,
}

impl From<command::Command> for Command {
    fn from(command: command::Command) -> Self {
        match command {
            command::Command::OpenInbox => Self::OpenInbox,
            command::Command::ShowRequest(request_identifier) => Self::ShowRequest {
                request_identifier: request_identifier.0,
            },
            command::Command::OpenSession(session_identifier) => Self::OpenSession {
                session_identifier: session_identifier.0,
            },
            command::Command::ToggleProject(project) => Self::ToggleProject {
                project: project.into(),
            },
            command::Command::AskPlugin { plugin, command } => Self::AskPlugin {
                plugin_identifier: plugin.0,
                command_identifier: command.0,
            },
            command::Command::OpenPluginPanel(plugin) => Self::OpenPluginPanel {
                plugin_identifier: plugin.0,
            },
            command::Command::NewSession => Self::NewSession,
            command::Command::DismissFinishedSessions => Self::DismissFinishedSessions,
            command::Command::OpenSettings => Self::OpenSettings,
            command::Command::HideUntilNeeded => Self::HideUntilNeeded,
            command::Command::Quit => Self::Quit,
        }
    }
}

impl From<Command> for command::Command {
    fn from(command: Command) -> Self {
        match command {
            Command::OpenInbox => Self::OpenInbox,
            Command::ShowRequest { request_identifier } => {
                Self::ShowRequest(RequestIdentifier(request_identifier))
            }
            Command::OpenSession { session_identifier } => {
                Self::OpenSession(SessionIdentifier(session_identifier))
            }
            Command::ToggleProject { project } => Self::ToggleProject(project.into()),
            Command::AskPlugin {
                plugin_identifier,
                command_identifier,
            } => Self::AskPlugin {
                plugin: PluginIdentifier(plugin_identifier),
                command: CommandIdentifier(command_identifier),
            },
            Command::OpenPluginPanel { plugin_identifier } => {
                Self::OpenPluginPanel(PluginIdentifier(plugin_identifier))
            }
            Command::NewSession => Self::NewSession,
            Command::DismissFinishedSessions => Self::DismissFinishedSessions,
            Command::OpenSettings => Self::OpenSettings,
            Command::HideUntilNeeded => Self::HideUntilNeeded,
            Command::Quit => Self::Quit,
        }
    }
}
