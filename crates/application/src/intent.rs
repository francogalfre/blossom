use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};
use blossom_domain::session::SessionIdentifier;

use crate::command::Command;
use crate::preferences::PreferenceChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: RequestIdentifier,
        option_identifier: PermissionOptionIdentifier,
    },
    ChangePreference(PreferenceChange),
    EngagePointer,
    RestPointer,
    MovePointerAway,
    ShowNextRequest,
    PutOffRequest,
    OpenSession(SessionIdentifier),
    OpenSelectedSession,
    ShowSessions,
    OpenMenu,
    CloseMenu,
    DismissSession(SessionIdentifier),
    SelectNextSession,
    SelectPreviousSession,
    ToggleCommandBar,
    CloseCommandBar,
    SearchCommands(String),
    SelectNextCommand,
    SelectPreviousCommand,
    RunCommand(Command),
}
