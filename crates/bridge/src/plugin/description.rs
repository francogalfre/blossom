use blossom_application::plugin;

use super::contributions::Contributions;
use crate::tile::Logo;

#[derive(uniffi::Record)]
pub struct PluginDescription {
    pub display_name: String,
    pub logo: Option<Logo>,
    pub contributions: Contributions,
}

impl From<plugin::PluginDescription> for PluginDescription {
    fn from(description: plugin::PluginDescription) -> Self {
        Self {
            display_name: description.display_name,
            logo: description.logo.map(Logo::from),
            contributions: description.contributions.into(),
        }
    }
}
