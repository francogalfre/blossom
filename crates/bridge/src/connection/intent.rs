use blossom_application::connection;

use super::IncludedAdapter;

#[derive(uniffi::Enum)]
pub enum ConnectionIntent {
    Inspect,
    Mark {
        adapter: IncludedAdapter,
        is_marked: bool,
    },
    Connect {
        adapter: IncludedAdapter,
    },
    Disconnect {
        adapter: IncludedAdapter,
    },
    ListRepositories,
    Watch {
        repositories: Vec<String>,
    },
}

impl From<ConnectionIntent> for connection::ConnectionIntent {
    fn from(intent: ConnectionIntent) -> Self {
        match intent {
            ConnectionIntent::Inspect => Self::Inspect,
            ConnectionIntent::Mark { adapter, is_marked } => Self::Mark {
                adapter: adapter.into(),
                is_marked,
            },
            ConnectionIntent::Connect { adapter } => Self::Connect(adapter.into()),
            ConnectionIntent::Disconnect { adapter } => Self::Disconnect(adapter.into()),
            ConnectionIntent::ListRepositories => Self::ListRepositories,
            ConnectionIntent::Watch { repositories } => Self::Watch(repositories),
        }
    }
}
