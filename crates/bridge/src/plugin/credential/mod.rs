mod kind;
mod unkept;

use std::collections::BTreeSet;

use blossom_application::plugin::Credential;
use kind::PluginCredentialKind;
pub use unkept::PluginUnkeptCredential;

#[derive(uniffi::Record)]
pub struct PluginCredential {
    pub host: String,
    pub kind: PluginCredentialKind,
    pub is_kept: bool,
}

impl PluginCredential {
    pub fn all(declared: &[Credential], kept: &BTreeSet<String>) -> Vec<Self> {
        declared
            .iter()
            .map(|credential| Self {
                host: credential.host.clone(),
                kind: credential.kind.into(),
                is_kept: kept.contains(&credential.host),
            })
            .collect()
    }
}
