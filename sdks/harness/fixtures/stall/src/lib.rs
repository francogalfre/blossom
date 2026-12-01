#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, Indicator, NetworkPermission, Permissions, Plugin,
    PluginManifest, Refusal, network,
};

const NAME: &str = "Stall";
const HOST: &str = "api.example.com";
const STATUS: &str = "https://api.example.com/status";

#[derive(Default)]
struct Stall;

impl Plugin for Stall {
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
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let value = loop {
            match network::get(STATUS, BTreeMap::new()) {
                Ok(_) => break "Reached",
                Err(Refusal::NotGranted) => break "Needs the network",
                Err(_) => {}
            }
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value: value.to_owned(),
        })
    }
}

blossom_plugin::plugin!(Stall);
