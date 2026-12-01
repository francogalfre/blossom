use blossom_application::plugin::UnkeptCredential;

#[derive(uniffi::Record)]
pub struct PluginUnkeptCredential {
    pub plugin_identifier: String,
    pub host: String,
}

impl From<UnkeptCredential> for PluginUnkeptCredential {
    fn from(unkept: UnkeptCredential) -> Self {
        Self {
            plugin_identifier: unkept.plugin.0,
            host: unkept.host,
        }
    }
}
