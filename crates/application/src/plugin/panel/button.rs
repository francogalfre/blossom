use crate::plugin::CommandIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub command: CommandIdentifier,
}
