#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, Indicator, NetworkPermission, Permissions, Plugin,
    PluginManifest, Setting, network, settings,
};

const NAME: &str = "Steer";
const HOST: &str = "api.example.com";
const SERVER: &str = "server";
const SERVER_TITLE: &str = "Server";

#[derive(Default)]
struct Steer;

impl Plugin for Steer {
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
                files: None,
            },
            settings: vec![Setting {
                key: SERVER.to_owned(),
                title: SERVER_TITLE.to_owned(),
                help: None,
                default: HOST.to_owned(),
            }],
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let server = settings::values()
            .ok()
            .and_then(|values| values.get(SERVER).cloned())
            .unwrap_or_else(|| HOST.to_owned());
        let value = match network::get(&format!("https://{server}/status"), BTreeMap::new()) {
            Ok(_) => "Reached",
            Err(_) => "Unreachable",
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value: value.to_owned(),
        })
    }
}

blossom_plugin::plugin!(Steer);
