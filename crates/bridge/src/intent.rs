use blossom_application::adapter::AdapterIdentifier;
use blossom_application::intent;
use blossom_domain::request::{PermissionOptionIdentifier, RequestIdentifier};

use crate::preferences::PreferenceChange;

#[derive(uniffi::Enum)]
pub enum Intent {
    DismissFinishedSessions,
    ResolveRequest {
        request_identifier: String,
        option_identifier: String,
    },
    ChangePreference {
        change: PreferenceChange,
    },
    EngagePointer,
    ShowNextRequest,
    PutOffRequest,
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
                option_identifier: PermissionOptionIdentifier(option_identifier),
            },
            Intent::ChangePreference { change } => Self::ChangePreference(change.into()),
            Intent::EngagePointer => Self::EngagePointer,
            Intent::ShowNextRequest => Self::ShowNextRequest,
            Intent::PutOffRequest => Self::PutOffRequest,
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
        }
    }
}
