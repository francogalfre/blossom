use super::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contributions {
    pub has_indicator: bool,
    pub commands: Vec<Command>,
    pub has_panel: bool,
}
