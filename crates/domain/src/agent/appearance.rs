use super::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentAppearance {
    pub background: Color,
    pub foreground: Color,
}
