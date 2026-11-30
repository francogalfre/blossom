use super::{AgentAppearance, AgentIdentifier};

const MAXIMUM_INITIAL_COUNT: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentIdentity {
    pub identifier: AgentIdentifier,
    pub display_name: String,
    pub appearance: AgentAppearance,
}

impl AgentIdentity {
    pub fn initials(&self) -> String {
        self.display_name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(MAXIMUM_INITIAL_COUNT)
            .flat_map(char::to_uppercase)
            .collect()
    }
}
