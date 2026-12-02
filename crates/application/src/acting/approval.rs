#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    AskBeforeCommands,
    AskBeforeEdits,
}
