use blossom_application::mode;

use super::kind::CommandGroupKind;
use super::result::CommandResult;

#[derive(uniffi::Record)]
pub struct CommandGroup {
    pub kind: CommandGroupKind,
    pub results: Vec<CommandResult>,
}

impl From<mode::CommandGroup> for CommandGroup {
    fn from(group: mode::CommandGroup) -> Self {
        Self {
            kind: group.kind.into(),
            results: group.results.into_iter().map(CommandResult::from).collect(),
        }
    }
}
