use blossom_application::plugin;
use blossom_domain::initials;

use crate::tile::Logo;

#[derive(uniffi::Record)]
pub struct PluginTile {
    pub display_name: String,
    pub initials: String,
    pub logo: Option<Logo>,
}

impl From<&plugin::PluginDescription> for PluginTile {
    fn from(description: &plugin::PluginDescription) -> Self {
        Self {
            display_name: description.display_name.clone(),
            initials: initials::of(&description.display_name),
            logo: description.logo.clone().map(Logo::from),
        }
    }
}
