#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use blossom_plugin::{
    Block, CONTRACT_VERSION, Contributions, Indicator, Panel, Permissions, Plugin, PluginManifest,
    Row, StageStatus,
};

const NAME: &str = "Template";
const READY: &str = "Ready";

#[derive(Default)]
struct TemplatePlugin;

impl Plugin for TemplatePlugin {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: true,
            },
            permissions: Permissions::default(),
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: NAME.to_owned(),
            value: READY.to_owned(),
        })
    }

    fn panel(&mut self) -> Option<Panel> {
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: None,
            blocks: vec![Block::Rows {
                rows: vec![Row {
                    title: READY.to_owned(),
                    subtitle: None,
                    value: None,
                    status: Some(StageStatus::Completed),
                }],
            }],
        })
    }
}

blossom_plugin::plugin!(TemplatePlugin);
