use super::AdapterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredAdapter {
    pub command: AdapterCommand,
    pub is_enabled: bool,
}
