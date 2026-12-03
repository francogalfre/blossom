use blossom_application::acting;

#[derive(uniffi::Enum)]
pub enum Approval {
    AskBeforeCommands,
    AskBeforeEdits,
}

impl From<acting::Approval> for Approval {
    fn from(approval: acting::Approval) -> Self {
        match approval {
            acting::Approval::AskBeforeCommands => Self::AskBeforeCommands,
            acting::Approval::AskBeforeEdits => Self::AskBeforeEdits,
        }
    }
}

impl From<Approval> for acting::Approval {
    fn from(approval: Approval) -> Self {
        match approval {
            Approval::AskBeforeCommands => Self::AskBeforeCommands,
            Approval::AskBeforeEdits => Self::AskBeforeEdits,
        }
    }
}
