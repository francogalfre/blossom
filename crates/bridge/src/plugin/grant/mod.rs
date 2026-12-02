mod holder;
mod kind;

use blossom_application::plugin::{Grant, PluginRegistry};
use holder::PluginHolder;
use kind::PluginGrantKind;

#[derive(uniffi::Record)]
pub struct PluginGrant {
    pub kind: PluginGrantKind,
    pub target: String,
    pub plugins: Vec<PluginHolder>,
}

impl PluginGrant {
    pub fn all(registry: &PluginRegistry) -> Vec<Self> {
        registry
            .grants()
            .into_iter()
            .map(|holders| {
                let (kind, target) = match holders.grant {
                    Grant::Network(host) => (PluginGrantKind::Network, host),
                    Grant::Sending(host) => (PluginGrantKind::Sending, host),
                    Grant::Token(host) => (PluginGrantKind::Token, host),
                    Grant::SendingWithToken(host) => (PluginGrantKind::SendingWithToken, host),
                    Grant::File(path) => (PluginGrantKind::File, path),
                    Grant::Folder(path) => (PluginGrantKind::Folder, path),
                    Grant::Alerts => (PluginGrantKind::Alerts, String::new()),
                };
                Self {
                    kind,
                    target,
                    plugins: holders
                        .plugins
                        .iter()
                        .map(|identifier| PluginHolder::of(identifier, registry))
                        .collect(),
                }
            })
            .collect()
    }
}
