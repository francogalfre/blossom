use super::Grant;
use crate::plugin::PluginIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantHolders {
    pub grant: Grant,
    pub plugins: Vec<PluginIdentifier>,
}
