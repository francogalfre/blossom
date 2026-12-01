use super::{AgentAppearance, AgentIdentifier};
use crate::initials;
use crate::logo::Logo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentIdentity {
    pub identifier: AgentIdentifier,
    pub display_name: String,
    pub appearance: AgentAppearance,
    pub logo: Option<Logo>,
}

impl AgentIdentity {
    pub fn initials(&self) -> String {
        initials::of(&self.display_name)
    }
}
