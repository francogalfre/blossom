mod identifier;

pub use identifier::CommandIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub identifier: CommandIdentifier,
    pub title: String,
}
