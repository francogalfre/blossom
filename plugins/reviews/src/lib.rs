#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod age;
mod answer;
mod checks;
mod group;
mod pause;
mod pull;
mod reading;
mod review;
mod scope;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, CredentialKind,
    CredentialPermission, Indicator, NetworkPermission, Panel, Permissions, Plugin, PluginManifest,
    Setting, clock,
};

use group::Group;
use pause::Pause;
use pull::PAGES;
use reading::{HOST, Reading, counted};
use scope::WITHIN;

const NAME: &str = "Reviews";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";
const SHOWN_PULLS: usize = 10;
const WITHIN_TITLE: &str = "Only within";
const WITHIN_HELP: &str =
    "Up to five owners or owner/name on GitHub, separated by spaces; empty for every repository";

#[derive(Default)]
struct Reviews {
    reading: Option<Reading>,
    pause: Option<Pause>,
}

impl Plugin for Reviews {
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
                    sends: vec![HOST.to_owned()],
                    credentials: [HOST, PAGES]
                        .into_iter()
                        .map(|host| CredentialPermission {
                            host: host.to_owned(),
                            kind: CredentialKind::Bearer,
                        })
                        .collect(),
                    sends_with_credential: vec![HOST.to_owned()],
                }),
                files: None,
            },
            settings: vec![Setting {
                key: WITHIN.to_owned(),
                title: WITHIN_TITLE.to_owned(),
                help: Some(WITHIN_HELP.to_owned()),
                default: String::new(),
            }],
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: NAME.to_owned(),
            value: self.read().summary(),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        if command_identifier != REFRESH {
            return None;
        }
        self.read();
        self.panel()
    }

    fn panel(&mut self) -> Option<Panel> {
        if self.reading.is_none() {
            self.read();
        }
        let now_seconds = clock::now().ok().map(|moment| moment.seconds);
        let minutes_left = self
            .pause
            .zip(now_seconds)
            .and_then(|(pause, now)| pause.minutes_left_at(now));
        let reading = self.reading.as_ref()?;
        let (subtitle, mut blocks) = match reading {
            Reading::Listed { waiting, yours } => (
                "Open pull requests on GitHub, latest update first".to_owned(),
                [
                    group(
                        waiting,
                        "Waiting for your review",
                        "Nothing waiting for your review",
                        now_seconds,
                    ),
                    group(yours, "Yours", "None of yours open", now_seconds),
                ]
                .concat(),
            ),
            Reading::NeedsTheNetwork => (
                "Turn on its network in Settings".to_owned(),
                vec![chips("Needs the network")],
            ),
            Reading::NeedsItsToken => (
                "Keep a token of GitHub for api.github.com in Settings, and let it send with it"
                    .to_owned(),
                vec![chips("Needs its token")],
            ),
            Reading::NeedsAScope => (
                "Name owners or owner/name on GitHub in its setting, or leave it empty".to_owned(),
                vec![chips("Check its setting")],
            ),
            limited if limited.is_limited() => (
                match minutes_left {
                    Some(1) => "GitHub limits its requests; it asks again in a minute".to_owned(),
                    Some(minutes) => {
                        format!("GitHub limits its requests; it asks again in {minutes} minutes")
                    }
                    None => "GitHub limits its requests; Refresh later".to_owned(),
                },
                vec![chips(&limited.summary())],
            ),
            other => (
                "GitHub did not answer as expected".to_owned(),
                vec![chips(&other.summary())],
            ),
        };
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

impl Reviews {
    fn read(&mut self) -> &Reading {
        let now_seconds = clock::now().ok().map(|moment| moment.seconds);
        let is_paused = self
            .pause
            .zip(now_seconds)
            .is_some_and(|(pause, now)| pause.minutes_left_at(now).is_some());
        let reading = match self.reading.take() {
            Some(reading) if is_paused => reading,
            _ => {
                let reading = Reading::now();
                self.pause = match (reading.is_limited(), now_seconds) {
                    (true, Some(now)) => Some(Pause::after(self.pause, now)),
                    _ => None,
                };
                reading
            }
        };
        self.reading.insert(reading)
    }
}

fn group(group: &Group, title: &str, empty: &str, now_seconds: Option<u64>) -> Vec<Block> {
    if group.total == 0 {
        return vec![chips(empty)];
    }
    if group.pulls.is_empty() {
        return vec![chips(&format!(
            "{title}: {}, none readable",
            counted(group.total)
        ))];
    }
    let shown = &group.pulls[..group.pulls.len().min(SHOWN_PULLS)];
    let heading = match group.has_more_than(SHOWN_PULLS) {
        true => format!("{title}: {} of {}", shown.len(), counted(group.total)),
        false => format!("{title}: {}", shown.len()),
    };
    let mut blocks = vec![
        chips(&heading),
        Block::Rows {
            rows: shown.iter().map(|pull| pull.row(now_seconds)).collect(),
        },
    ];
    let links: Vec<_> = shown.iter().filter_map(|pull| pull.link()).collect();
    if !links.is_empty() {
        blocks.push(Block::Links { links });
    }
    blocks
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

blossom_plugin::plugin!(Reviews);
