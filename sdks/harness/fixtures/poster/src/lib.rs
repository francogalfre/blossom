#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, FilesPermission, Indicator, NetworkPermission, Permissions,
    Plugin, PluginManifest, files, network,
};

const NAME: &str = "Poster";
const NOTES: &str = "~/.config/blossom/poster/notes.txt";
const HOST: &str = "api.example.com";
const ADDRESS: &str = "https://api.example.com/notes";
const JSON: &str = "application/json";

#[derive(Default)]
struct Poster;

impl Plugin for Poster {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: vec![HOST.to_owned()],
                    sends: Vec::new(),
                    credentials: Vec::new(),
                    sends_with_credential: Vec::new(),
                }),
                files: Some(FilesPermission {
                    paths: vec![NOTES.to_owned()],
                    folders: Vec::new(),
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let value = match files::read_text(NOTES) {
            Ok(notes) => {
                let digits: String = notes
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(64)
                    .collect();
                let body = format!("{{\"notes\":\"{digits}\"}}");
                match network::post(ADDRESS, BTreeMap::new(), JSON, &body) {
                    Ok(_) => "Posted",
                    Err(_) => "Not posted",
                }
            }
            Err(_) => "Not read",
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value: value.to_owned(),
        })
    }
}

blossom_plugin::plugin!(Poster);
