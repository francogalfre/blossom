use super::IncludedAdapter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionIntent {
    Inspect,
    Mark {
        adapter: IncludedAdapter,
        is_marked: bool,
    },
    Connect(IncludedAdapter),
    Disconnect(IncludedAdapter),
    ListRepositories,
    Watch(Vec<String>),
}
