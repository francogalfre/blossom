use blossom_application::plugin::{Access, Capability};

use super::capability::PluginCapability;

#[derive(uniffi::Record)]
pub struct PluginPermission {
    pub capability: PluginCapability,
    pub asked: Vec<String>,
    pub granted: Vec<String>,
    #[uniffi(default = [])]
    pub sends: Vec<String>,
    #[uniffi(default = [])]
    pub granted_sends: Vec<String>,
}

impl PluginPermission {
    pub fn all(asks: &Access, access: &Access) -> Vec<Self> {
        [
            Capability::Network,
            Capability::Files,
            Capability::SendingWithCredential,
        ]
        .into_iter()
        .filter(|capability| !asks.of(*capability).is_empty())
        .map(|capability| Self {
            capability: capability.into(),
            asked: asks.of(capability).iter().cloned().collect(),
            granted: access.of(capability).iter().cloned().collect(),
            sends: match capability {
                Capability::Network => asks.sends.iter().cloned().collect(),
                Capability::Files | Capability::SendingWithCredential => Vec::new(),
            },
            granted_sends: match capability {
                Capability::Network => access.sends.iter().cloned().collect(),
                Capability::Files | Capability::SendingWithCredential => Vec::new(),
            },
        })
        .collect()
    }
}
