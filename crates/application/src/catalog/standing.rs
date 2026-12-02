use std::collections::BTreeSet;

use super::CatalogEntry;
use crate::plugin::{Access, FolderName, PluginRegistry};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Available,
    Added,
    Replaces {
        asks_more: Access,
        more_folders: Vec<FolderName>,
        asks_more_alerts: bool,
    },
}

impl Standing {
    pub fn of(entry: &CatalogEntry, plugins: &PluginRegistry) -> Self {
        if !plugins.is_installed(&entry.identifier) {
            return Self::Available;
        }
        let installed = plugins.description(&entry.identifier);
        if installed.is_some_and(|description| description.digest == entry.digest) {
            return Self::Added;
        }
        let asks = installed.map(|description| &description.asks);
        Self::Replaces {
            asks_more: Access {
                hosts: beyond(&entry.asks.hosts, asks.map(|asks| &asks.hosts)),
                sends: beyond(&entry.asks.sends, asks.map(|asks| &asks.sends)),
                paths: beyond(&entry.asks.paths, asks.map(|asks| &asks.paths)),
                sends_with_credential: beyond(
                    &entry.asks.sends_with_credential,
                    asks.map(|asks| &asks.sends_with_credential),
                ),
                credentials: entry
                    .credentials
                    .iter()
                    .filter(|credential| {
                        installed
                            .is_none_or(|description| !description.credentials.contains(credential))
                    })
                    .map(|credential| (credential.host.clone(), credential.kind))
                    .collect(),
                ..Access::default()
            },
            more_folders: entry
                .folders
                .iter()
                .filter(|folder| {
                    installed.is_none_or(|description| !description.asks_for_folder(folder))
                })
                .cloned()
                .collect(),
            asks_more_alerts: entry.asks_for_alerts
                && !installed.is_some_and(|description| description.asks_for_alerts),
        }
    }
}

fn beyond(listed: &BTreeSet<String>, installed: Option<&BTreeSet<String>>) -> BTreeSet<String> {
    listed
        .iter()
        .filter(|value| installed.is_none_or(|installed| !installed.contains(*value)))
        .cloned()
        .collect()
}
