#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod answer;
mod deployment;
mod reading;
mod scope;
mod state;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, CredentialKind,
    CredentialPermission, Indicator, Link, NetworkPermission, Panel, Permissions, Plugin,
    PluginManifest, Setting, clock,
};

use deployment::Deployment;
use reading::Reading;
use scope::{COUNT, DEFAULT_COUNT, HOST, PAGES, TEAM};

const NAME: &str = "Vercel";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";

#[derive(Default)]
struct Vercel {
    reading: Option<Reading>,
}

impl Plugin for Vercel {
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
                    hosts: vec![HOST.to_owned(), PAGES.to_owned()],
                    sends: Vec::new(),
                    credentials: [HOST, PAGES]
                        .into_iter()
                        .map(|host| CredentialPermission {
                            host: host.to_owned(),
                            kind: CredentialKind::Bearer,
                        })
                        .collect(),
                    sends_with_credential: Vec::new(),
                }),
                files: None,
            },
            settings: vec![
                Setting {
                    key: TEAM.to_owned(),
                    title: "Team".to_owned(),
                    help: Some(
                        "The ID or the slug of a team, for a token of the whole account; empty for its default team"
                            .to_owned(),
                    ),
                    default: String::new(),
                },
                Setting {
                    key: COUNT.to_owned(),
                    title: "Deployments".to_owned(),
                    help: Some("How many of the latest to show, from 1 to 20".to_owned()),
                    default: DEFAULT_COUNT.to_string(),
                },
            ],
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
        let reading = &*self.reading.get_or_insert_with(Reading::now);
        let (subtitle, listed) = match reading {
            Reading::Listed(deployments) if deployments.is_empty() => (
                "Vercel lists no deployment for this token and team".to_owned(),
                chips("No deployments"),
            ),
            Reading::Listed(deployments) => {
                let now_seconds = clock::now().ok().map(|moment| moment.seconds);
                (
                    match deployments.len() {
                        1 => "The latest deployment".to_owned(),
                        count => format!("The latest {count} deployments, newest first"),
                    },
                    Block::Rows {
                        rows: deployments
                            .iter()
                            .map(|deployment| deployment.row(now_seconds))
                            .collect(),
                    },
                )
            }
            Reading::NeedsTheNetwork => (
                "Turn on its network in Settings".to_owned(),
                chips("Needs the network"),
            ),
            Reading::NeedsItsToken => (
                "Keep a token of Vercel for it in Settings".to_owned(),
                chips("Needs its token"),
            ),
            Reading::TokenRefused => (
                "Vercel refused the token; check it, and the team, in Settings".to_owned(),
                chips("Token refused"),
            ),
            Reading::RateLimited => (
                "Vercel limits how often it is asked; Refresh later".to_owned(),
                chips("Rate limited"),
            ),
            Reading::UnknownTeam => (
                "The team in Settings is not an ID or a slug".to_owned(),
                chips("Check its team"),
            ),
            other => (
                "Vercel did not answer as expected".to_owned(),
                chips(&other.summary()),
            ),
        };
        let links: Vec<Link> = match reading {
            Reading::Listed(deployments) => {
                deployments.iter().filter_map(Deployment::link).collect()
            }
            _ => Vec::new(),
        };
        let mut blocks = vec![listed];
        if !links.is_empty() {
            blocks.push(Block::Links { links });
        }
        blocks.push(Block::Buttons {
            buttons: vec![Button {
                label: REFRESH_TITLE.to_owned(),
                command_identifier: REFRESH.to_owned(),
            }],
        });
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle),
            blocks,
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

blossom_plugin::plugin!(Vercel);
