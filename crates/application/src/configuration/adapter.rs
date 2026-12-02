use super::AdapterSource;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredAdapter {
    pub source: AdapterSource,
    pub is_enabled: bool,
}
