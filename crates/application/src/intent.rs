use blossom_domain::request::{Answer, OptionIdentifier, RequestIdentifier};
use blossom_domain::session::SessionIdentifier;

use crate::acting::ActingIntent;
use crate::adapter::AdapterIdentifier;
use crate::catalog::CatalogIntent;
use crate::command::Command;
use crate::connection::ConnectionIntent;
use crate::fresh::NewSessionChoice;
use crate::plugin::PluginIntent;
use crate::preferences::PreferenceChange;
use crate::project::{Project, ProjectName};
use crate::state::InboxSubject;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: RequestIdentifier,
        option_identifier: OptionIdentifier,
    },
    ResolveRequestWithNote {
        request_identifier: RequestIdentifier,
        option_identifier: OptionIdentifier,
        note: String,
    },
    AnswerQuestions {
        request_identifier: RequestIdentifier,
        answers: Vec<Answer>,
    },
    JumpToTerminal(SessionIdentifier),
    ChangePreference(PreferenceChange),
    EngagePointer,
    RestPointer,
    MovePointerAway,
    OpenPeek,
    ClosePeek,
    ShowNextRequest(RequestIdentifier),
    PutOffRequest,
    OpenInbox,
    SelectInboxRow(InboxSubject),
    PutAside(InboxSubject),
    OpenSession(SessionIdentifier),
    ChooseSelectedRow,
    ShowSessions,
    OpenMenu,
    CloseMenu,
    DismissSession(SessionIdentifier),
    SelectNextRow,
    SelectPreviousRow,
    ToggleProject(Project),
    ToggleFoldedProject(ProjectName),
    BeginRenaming,
    RenameSession {
        session_identifier: SessionIdentifier,
        title: String,
    },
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
    Act(ActingIntent),
    OpenReply(SessionIdentifier),
    CloseReply,
    OpenNewSession,
    CloseNewSession,
    ChooseForNewSession(NewSessionChoice),
    RemoveWorktree(String),
}
