use super::Access;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginSettings {
    pub is_enabled: bool,
    pub granted: Access,
}
