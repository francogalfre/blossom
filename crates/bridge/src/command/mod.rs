use blossom_application::command;
use blossom_domain::request::RequestIdentifier;
use blossom_domain::session::SessionIdentifier;

#[derive(uniffi::Enum)]
pub enum Command {
    ShowRequest { request_identifier: String },
    OpenSession { session_identifier: String },
    DismissFinishedSessions,
    OpenSettings,
    HideUntilNeeded,
    Quit,
}

impl From<command::Command> for Command {
    fn from(command: command::Command) -> Self {
        match command {
            command::Command::ShowRequest(request_identifier) => Self::ShowRequest {
                request_identifier: request_identifier.0,
            },
            command::Command::OpenSession(session_identifier) => Self::OpenSession {
                session_identifier: session_identifier.0,
            },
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
            Command::ShowRequest { request_identifier } => {
                Self::ShowRequest(RequestIdentifier(request_identifier))
            }
            Command::OpenSession { session_identifier } => {
                Self::OpenSession(SessionIdentifier(session_identifier))
            }
            Command::DismissFinishedSessions => Self::DismissFinishedSessions,
            Command::OpenSettings => Self::OpenSettings,
            Command::HideUntilNeeded => Self::HideUntilNeeded,
            Command::Quit => Self::Quit,
        }
    }
}
