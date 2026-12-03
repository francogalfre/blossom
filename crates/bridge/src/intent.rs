use blossom_application::adapter::AdapterIdentifier;
use blossom_application::intent;
use blossom_domain::request::{OptionIdentifier, RequestIdentifier};
use blossom_domain::session::SessionIdentifier;

use crate::acting::ActingIntent;
use crate::catalog::CatalogIntent;
use crate::command::Command;
use crate::connection::ConnectionIntent;
use crate::fresh::NewSessionChoice;
use crate::mode::InboxSubject;
use crate::plugin::PluginIntent;
use crate::preferences::PreferenceChange;
use crate::project::{Project, ProjectName};
use crate::request::QuestionAnswer;

#[derive(uniffi::Enum)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: String,
        option_identifier: String,
    },
    ResolveRequestWithNote {
        request_identifier: String,
        option_identifier: String,
        note: String,
    },
    AnswerQuestions {
        request_identifier: String,
        answers: Vec<QuestionAnswer>,
    },
    JumpToTerminal {
        session_identifier: String,
    },
    ChangePreference {
        change: PreferenceChange,
    },
    EngagePointer,
    ShowNextRequest {
        request_identifier: String,
    },
    PutOffRequest,
    OpenInbox,
    SelectInboxRow {
        subject: InboxSubject,
    },
    PutAside {
        subject: InboxSubject,
    },
    RestPointer,
    MovePointerAway,
    OpenPeek,
    ClosePeek,
    OpenSession {
        session_identifier: String,
    },
    ChooseSelectedRow,
    ShowSessions,
    OpenMenu,
    CloseMenu,
    DismissSession {
        session_identifier: String,
    },
    SelectNextRow,
    SelectPreviousRow,
    ToggleProject {
        project: Project,
    },
    ToggleFoldedProject {
        name: ProjectName,
    },
    BeginRenaming,
    RenameSession {
        session_identifier: String,
        title: String,
    },
    SwitchAdapter {
        adapter_identifier: String,
        is_on: bool,
    },
    AddAdapter {
        command_line: String,
    },
    RemoveAdapter {
        adapter_identifier: String,
    },
    RestartAdapter {
        adapter_identifier: String,
    },
    ContinueIntroduction,
    CloseIntroduction,
    ToggleCommandBar,
    CloseCommandBar,
    StepBack,
    SearchCommands {
        query: String,
    },
    SelectNextCommand,
    SelectPreviousCommand,
    RunCommand {
        command: Command,
    },
    ManagePlugin {
        intent: PluginIntent,
    },
    ManageCatalog {
        intent: CatalogIntent,
    },
    ManageConnection {
        intent: ConnectionIntent,
    },
    Act {
        intent: ActingIntent,
    },
    OpenReply {
        session_identifier: String,
    },
    CloseReply,
    OpenNewSession,
    CloseNewSession,
    ChooseForNewSession {
        choice: NewSessionChoice,
    },
    RemoveWorktree {
        folder: String,
    },
}

impl From<Intent> for intent::Intent {
    fn from(intent: Intent) -> Self {
        match intent {
            Intent::DismissFinishedSessions => Self::DismissFinishedSessions,
            Intent::ResolveRequest {
                request_identifier,
                option_identifier,
            } => Self::ResolveRequest {
                request_identifier: RequestIdentifier(request_identifier),
                option_identifier: OptionIdentifier(option_identifier),
            },
            Intent::ResolveRequestWithNote {
                request_identifier,
                option_identifier,
                note,
            } => Self::ResolveRequestWithNote {
                request_identifier: RequestIdentifier(request_identifier),
                option_identifier: OptionIdentifier(option_identifier),
                note,
            },
            Intent::AnswerQuestions {
                request_identifier,
                answers,
            } => Self::AnswerQuestions {
                request_identifier: RequestIdentifier(request_identifier),
                answers: answers.into_iter().map(Into::into).collect(),
            },
            Intent::JumpToTerminal { session_identifier } => {
                Self::JumpToTerminal(SessionIdentifier(session_identifier))
            }
            Intent::ChangePreference { change } => Self::ChangePreference(change.into()),
            Intent::EngagePointer => Self::EngagePointer,
            Intent::ShowNextRequest { request_identifier } => {
                Self::ShowNextRequest(RequestIdentifier(request_identifier))
            }
            Intent::PutOffRequest => Self::PutOffRequest,
            Intent::OpenInbox => Self::OpenInbox,
            Intent::SelectInboxRow { subject } => Self::SelectInboxRow(subject.into()),
            Intent::PutAside { subject } => Self::PutAside(subject.into()),
            Intent::RestPointer => Self::RestPointer,
            Intent::MovePointerAway => Self::MovePointerAway,
            Intent::OpenPeek => Self::OpenPeek,
            Intent::ClosePeek => Self::ClosePeek,
            Intent::OpenSession { session_identifier } => {
                Self::OpenSession(SessionIdentifier(session_identifier))
            }
            Intent::ChooseSelectedRow => Self::ChooseSelectedRow,
            Intent::ShowSessions => Self::ShowSessions,
            Intent::OpenMenu => Self::OpenMenu,
            Intent::CloseMenu => Self::CloseMenu,
            Intent::DismissSession { session_identifier } => {
                Self::DismissSession(SessionIdentifier(session_identifier))
            }
            Intent::SelectNextRow => Self::SelectNextRow,
            Intent::SelectPreviousRow => Self::SelectPreviousRow,
            Intent::ToggleProject { project } => Self::ToggleProject(project.into()),
            Intent::ToggleFoldedProject { name } => Self::ToggleFoldedProject(name.into()),
            Intent::BeginRenaming => Self::BeginRenaming,
            Intent::RenameSession {
                session_identifier,
                title,
            } => Self::RenameSession {
                session_identifier: SessionIdentifier(session_identifier),
                title,
            },
            Intent::SwitchAdapter {
                adapter_identifier,
                is_on,
            } => Self::SwitchAdapter {
                adapter_identifier: AdapterIdentifier(adapter_identifier),
                is_on,
            },
            Intent::AddAdapter { command_line } => Self::AddAdapter { command_line },
            Intent::RemoveAdapter { adapter_identifier } => {
                Self::RemoveAdapter(AdapterIdentifier(adapter_identifier))
            }
            Intent::RestartAdapter { adapter_identifier } => {
                Self::RestartAdapter(AdapterIdentifier(adapter_identifier))
            }
            Intent::ContinueIntroduction => Self::ContinueIntroduction,
            Intent::CloseIntroduction => Self::CloseIntroduction,
            Intent::ToggleCommandBar => Self::ToggleCommandBar,
            Intent::CloseCommandBar => Self::CloseCommandBar,
            Intent::StepBack => Self::StepBack,
            Intent::SearchCommands { query } => Self::SearchCommands(query),
            Intent::SelectNextCommand => Self::SelectNextCommand,
            Intent::SelectPreviousCommand => Self::SelectPreviousCommand,
            Intent::RunCommand { command } => Self::RunCommand(command.into()),
            Intent::ManagePlugin { intent } => Self::ManagePlugin(intent.into()),
            Intent::ManageCatalog { intent } => Self::ManageCatalog(intent.into()),
            Intent::ManageConnection { intent } => Self::ManageConnection(intent.into()),
            Intent::Act { intent } => Self::Act(intent.into()),
            Intent::OpenReply { session_identifier } => {
                Self::OpenReply(SessionIdentifier(session_identifier))
            }
            Intent::CloseReply => Self::CloseReply,
            Intent::OpenNewSession => Self::OpenNewSession,
            Intent::CloseNewSession => Self::CloseNewSession,
            Intent::ChooseForNewSession { choice } => Self::ChooseForNewSession(choice.into()),
            Intent::RemoveWorktree { folder } => Self::RemoveWorktree(folder),
        }
    }
}
