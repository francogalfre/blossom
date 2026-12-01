use std::collections::BTreeSet;

use super::Capability;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Access {
    pub hosts: BTreeSet<String>,
    pub paths: BTreeSet<String>,
}

impl Access {
    pub fn of(&self, capability: Capability) -> &BTreeSet<String> {
        match capability {
            Capability::Network => &self.hosts,
            Capability::Files => &self.paths,
        }
    }

    pub fn set(&mut self, capability: Capability, scope: BTreeSet<String>) {
        match capability {
            Capability::Network => self.hosts = scope,
            Capability::Files => self.paths = scope,
        }
    }

    pub fn shared_with(&self, other: &Self) -> Self {
        Self {
            hosts: self.hosts.intersection(&other.hosts).cloned().collect(),
            paths: self.paths.intersection(&other.paths).cloned().collect(),
        }
    }
}
