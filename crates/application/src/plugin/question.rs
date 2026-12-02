use super::CommandIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    Indicator,
    Command(CommandIdentifier),
    Panel,
    Wake,
}
