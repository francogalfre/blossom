use blossom_application::plugin;

#[derive(uniffi::Record)]
pub struct PluginLink {
    pub label: String,
    pub address: String,
}

impl From<plugin::Link> for PluginLink {
    fn from(link: plugin::Link) -> Self {
        Self {
            label: link.label,
            address: link.address.text().to_owned(),
        }
    }
}
