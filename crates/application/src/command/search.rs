use super::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandSearch {
    pub query: String,
    pub selected: Option<Command>,
}
