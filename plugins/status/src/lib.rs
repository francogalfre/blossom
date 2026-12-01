#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod health;
mod page;
mod service;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Command, Contributions, Indicator, Link, NetworkPermission,
    Panel, Permissions, Plugin, PluginManifest, Row,
};

use health::Health;
use service::SERVICES;

const NAME: &str = "Status";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";

#[derive(Default)]
struct Status {
    checked: Option<Vec<Health>>,
}

impl Plugin for Status {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: vec![Command {
                    command_identifier: REFRESH.to_owned(),
                    title: REFRESH_TITLE.to_owned(),
                }],
                has_panel: true,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: SERVICES
                        .iter()
                        .map(|service| service.host.to_owned())
                        .collect(),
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
        let healths = self.check();
        Some(Indicator {
            label: NAME.to_owned(),
            value: summary(healths),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        if command_identifier != REFRESH {
            return None;
        }
        self.check();
        self.panel()
    }

    fn panel(&mut self) -> Option<Panel> {
        if self.checked.is_none() {
            self.check();
        }
        let healths = self.checked.as_deref().unwrap_or_default();
        let is_checked = !healths.contains(&Health::NotChecked);
        let subtitle = if is_checked {
            "From the public status pages"
        } else {
            "Turn on its network in Settings to check"
        };
        let rows = SERVICES
            .iter()
            .zip(healths.iter())
            .map(|(service, health)| Row {
                title: service.name.to_owned(),
                subtitle: Some(service.host.to_owned()),
                value: Some(health.label().to_owned()),
                status: health.status(),
            })
            .collect();
        let mut blocks = vec![Block::Rows { rows }];
        if is_checked {
            blocks.push(Block::Links {
                links: SERVICES
                    .iter()
                    .map(|service| Link {
                        label: format!("The status page of {}", service.name),
                        url: service.page(),
                    })
                    .collect(),
            });
        }
        blocks.push(Block::Buttons {
            buttons: vec![Button {
                label: REFRESH_TITLE.to_owned(),
                command_identifier: REFRESH.to_owned(),
            }],
        });
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle.to_owned()),
            blocks,
        })
    }
}

impl Status {
    fn check(&mut self) -> &[Health] {
        self.checked
            .insert(SERVICES.iter().map(Health::of).collect())
    }
}

fn summary(healths: &[Health]) -> String {
    let with_incidents = healths
        .iter()
        .filter(|health| health.has_an_incident())
        .count();
    let unknown = healths.iter().filter(|health| health.is_unknown()).count();
    let in_maintenance = healths
        .iter()
        .filter(|health| **health == Health::Maintenance)
        .count();
    if healths.contains(&Health::NotChecked) {
        "Needs the network".to_owned()
    } else if with_incidents == 1 {
        "1 with an incident".to_owned()
    } else if with_incidents > 1 {
        format!("{with_incidents} with incidents")
    } else if unknown > 0 {
        format!("{unknown} unknown")
    } else if in_maintenance > 0 {
        format!("{in_maintenance} in maintenance")
    } else {
        "All operational".to_owned()
    }
}

blossom_plugin::plugin!(Status);
