use std::collections::{BTreeMap, BTreeSet};

use super::{Capability, CredentialKind, FolderName, SettingKey};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Access {
    pub hosts: BTreeSet<String>,
    pub sends: BTreeSet<String>,
    pub paths: BTreeSet<String>,
    pub folders: BTreeMap<FolderName, String>,
    pub settings: BTreeMap<SettingKey, String>,
    pub sends_with_credential: BTreeSet<String>,
    pub credentials: BTreeMap<String, CredentialKind>,
}

static NO_SCOPE: BTreeSet<String> = BTreeSet::new();

impl Access {
    pub fn of(&self, capability: Capability) -> &BTreeSet<String> {
        match capability {
            Capability::Network => &self.hosts,
            Capability::Files => &self.paths,
            Capability::SendingWithCredential => &self.sends_with_credential,
            Capability::Alerts => &NO_SCOPE,
        }
    }

    pub fn set(&mut self, capability: Capability, scope: BTreeSet<String>) {
        match capability {
            Capability::Network => self.hosts = scope,
            Capability::Files => self.paths = scope,
            Capability::SendingWithCredential => self.sends_with_credential = scope,
            Capability::Alerts => {}
        }
    }
}
