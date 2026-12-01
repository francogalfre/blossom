use blossom_application::plugin;
use blossom_domain::initials;
use blossom_domain::logo;

use crate::tile::Logo;

#[derive(uniffi::Record)]
pub struct PluginTile {
    pub display_name: String,
    pub initials: String,
    pub logo: Option<Logo>,
}

impl PluginTile {
    pub(crate) fn named(display_name: &str, logo: Option<&logo::Logo>) -> Self {
        Self {
            display_name: display_name.to_owned(),
            initials: initials::of(display_name),
            logo: logo.cloned().map(Logo::from),
        }
    }
}

impl From<&plugin::PluginDescription> for PluginTile {
    fn from(description: &plugin::PluginDescription) -> Self {
        Self::named(&description.display_name, description.logo.as_ref())
    }
}
