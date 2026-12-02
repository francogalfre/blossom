use blossom_domain::request::{OptionIdentifier, RequestIdentifier};
use blossom_domain::session::SessionIdentifier;

use crate::adapter::AdapterIdentifier;
use crate::catalog::CatalogIntent;
use crate::command::Command;
use crate::connection::ConnectionIntent;
use crate::plugin::PluginIntent;
use crate::preferences::PreferenceChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: RequestIdentifier,
        option_identifier: OptionIdentifier,
    },
    ChangePreference(PreferenceChange),
    EngagePointer,
    RestPointer,
    MovePointerAway,
    OpenPeek,
    ClosePeek,
    ShowNextRequest(RequestIdentifier),
    PutOffRequest,
    OpenSession(SessionIdentifier),
    OpenSelectedSession,
    ShowSessions,
    OpenMenu,
    CloseMenu,
    DismissSession(SessionIdentifier),
    SelectNextSession,
    SelectPreviousSession,
    SwitchAdapter {
        adapter_identifier: AdapterIdentifier,
        is_on: bool,
    },
    AddAdapter {
        command_line: String,
    },
    RemoveAdapter(AdapterIdentifier),
    RestartAdapter(AdapterIdentifier),
    ContinueIntroduction,
    CloseIntroduction,
    ToggleCommandBar,
    CloseCommandBar,
    StepBack,
    SearchCommands(String),
    SelectNextCommand,
    SelectPreviousCommand,
    RunCommand(Command),
    ManagePlugin(PluginIntent),
    ManageCatalog(CatalogIntent),
    ManageConnection(ConnectionIntent),
}
