#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod answer;
mod reading;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, CredentialKind,
    CredentialPermission, Indicator, NetworkPermission, Panel, Permissions, Plugin, PluginManifest,
    Row,
};

use reading::{HOST, Reading};

const NAME: &str = "Linear";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";
const SHOWN_ISSUES: usize = 20;

#[derive(Default)]
struct Linear {
    reading: Option<Reading>,
}

impl Plugin for Linear {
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
                    hosts: vec![HOST.to_owned()],
                    sends: vec![HOST.to_owned()],
                    credentials: vec![CredentialPermission {
                        host: HOST.to_owned(),
                        kind: CredentialKind::Authorization,
                    }],
                    sends_with_credential: vec![HOST.to_owned()],
                }),
                files: None,
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let reading = self.reading.insert(Reading::now());
        Some(Indicator {
            label: NAME.to_owned(),
            value: reading.summary(),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        if command_identifier != REFRESH {
            return None;
        }
        self.reading = Some(Reading::now());
        self.panel()
    }

    fn panel(&mut self) -> Option<Panel> {
        let reading = self.reading.get_or_insert_with(Reading::now);
        let (subtitle, listed) = match reading {
            Reading::Assigned { issues, .. } if issues.is_empty() => (
                "Nothing assigned to you is open".to_owned(),
                chips("Nothing assigned"),
            ),
            Reading::Assigned { issues, has_more } => (
                match (issues.len(), *has_more) {
                    (1, _) => "1 open issue assigned to you".to_owned(),
                    (count, false) => format!("{count} open issues assigned to you"),
                    (count, true) => format!("The first {count} open issues assigned to you"),
                },
                Block::Rows {
                    rows: issues
                        .iter()
                        .take(SHOWN_ISSUES)
                        .map(|(identifier, title)| Row {
                            title: title.clone(),
                            subtitle: None,
                            value: Some(identifier.clone()),
                            status: None,
                        })
                        .collect(),
                },
            ),
            Reading::NeedsTheNetwork => (
                "Turn on its network in Settings".to_owned(),
                chips("Needs the network"),
            ),
            Reading::NeedsItsToken => (
                "Keep a token of Linear for it in Settings, and let it send with it".to_owned(),
                chips("Needs its token"),
            ),
            other => (
                "Linear did not answer as expected".to_owned(),
                chips(&other.summary()),
            ),
        };
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle),
            blocks: vec![
                listed,
                Block::Buttons {
                    buttons: vec![Button {
                        label: REFRESH_TITLE.to_owned(),
                        command_identifier: REFRESH.to_owned(),
                    }],
                },
            ],
        })
    }
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

blossom_plugin::plugin!(Linear);
