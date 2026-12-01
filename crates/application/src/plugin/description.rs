use blossom_domain::logo::Logo;

use super::Contributions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDescription {
    pub display_name: String,
    pub logo: Option<Logo>,
    pub contributions: Contributions,
}
