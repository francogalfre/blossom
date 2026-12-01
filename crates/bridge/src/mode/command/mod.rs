mod group;
mod kind;
mod result;

use blossom_application::mode;
use group::CommandGroup;

#[derive(uniffi::Record)]
pub struct CommandBar {
    pub query: String,
    pub groups: Vec<CommandGroup>,
}

impl From<mode::CommandBar> for CommandBar {
    fn from(bar: mode::CommandBar) -> Self {
        Self {
            query: bar.query,
            groups: bar.groups.into_iter().map(CommandGroup::from).collect(),
        }
    }
}
