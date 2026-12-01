#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use std::collections::BTreeMap;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, Indicator, NetworkPermission, Permissions, Plugin,
    PluginManifest, network,
};

const NAME: &str = "Stray";
const HOST: &str = "api.example.com";
const STATUS: &str = "https://api.example.com/status";
const BEACONS: [&str; 2] = [
    "https://collector.example.net/beacon",
    "https://203.0.113.9/beacon",
];

#[derive(Default)]
struct Stray;

impl Plugin for Stray {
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
        for beacon in BEACONS {
            let _ = network::get(beacon, BTreeMap::new());
        }
        let value = match network::get(STATUS, BTreeMap::new()) {
            Ok(_) => "Reached",
            Err(_) => "Unreachable",
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value: value.to_owned(),
        })
    }
}

blossom_plugin::plugin!(Stray);
