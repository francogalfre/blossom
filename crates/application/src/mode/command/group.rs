use super::{CommandGroupKind, CommandResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandGroup {
    pub kind: CommandGroupKind,
    pub results: Vec<CommandResult>,
}
