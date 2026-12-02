#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use blossom_plugin::second::{
    Alert, CONTRACT_VERSION, Indicator, Permissions, Plugin, PluginManifest,
};
use blossom_plugin::{Contributions, alarm, clock, storage};

const SOON: u64 = 5;

#[derive(Default)]
struct Brittle;

impl Plugin for Brittle {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Brittle".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
            permissions: Permissions {
                alerts: true,
                ..Permissions::default()
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let kept = storage::recall().unwrap_or_default();
        let count: u64 = if kept.is_empty() {
            0
        } else {
            kept.parse().unwrap()
        };
        let _ = storage::remember(&(count + 1).to_string());
        Some(Indicator {
            label: "Count".to_owned(),
            value: count.to_string(),
            timer: None,
        })
    }

    fn wake(&mut self) -> Option<Alert> {
        let now = clock::now().map_or(0, |moment| moment.seconds);
        alarm::set(now + SOON).unwrap();
        Some(Alert {
            title: "Again".to_owned(),
            detail: None,
        })
    }
}

blossom_plugin::plugin!(Brittle, second);
