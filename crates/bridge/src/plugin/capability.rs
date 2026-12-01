use blossom_application::plugin::Capability;

#[derive(uniffi::Enum)]
pub enum PluginCapability {
    Network,
    Files,
}

impl From<PluginCapability> for Capability {
    fn from(capability: PluginCapability) -> Self {
        match capability {
            PluginCapability::Network => Self::Network,
            PluginCapability::Files => Self::Files,
        }
    }
}

impl From<Capability> for PluginCapability {
    fn from(capability: Capability) -> Self {
        match capability {
            Capability::Network => Self::Network,
            Capability::Files => Self::Files,
        }
    }
}
