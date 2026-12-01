#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod dependency;
mod listed;
mod look;
mod lookup;
mod stop;

use std::collections::BTreeMap;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, FilesPermission, Indicator,
    NetworkPermission, Panel, Permissions, Plugin, PluginManifest, Refusal,
};

use look::{Look, PACKAGE, row};
use lookup::{HOST, Lookup};
use stop::Stop;

const NAME: &str = "Outdated";
const AGAIN: &str = "again";
const AGAIN_TITLE: &str = "Check again";
const SHOWN_DEPENDENCIES: usize = 20;

#[derive(Default)]
struct Outdated {
    latest: BTreeMap<String, Lookup>,
}

impl Plugin for Outdated {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: vec![Command {
                    command_identifier: AGAIN.to_owned(),
                    title: AGAIN_TITLE.to_owned(),
                }],
                has_panel: true,
            },
            permissions: Permissions {
                network: Some(NetworkPermission {
                    hosts: vec![HOST.to_owned()],
                    sends: vec![HOST.to_owned()],
                    credentials: Vec::new(),
                    sends_with_credential: Vec::new(),
                }),
                files: Some(FilesPermission {
                    paths: vec![PACKAGE.to_owned()],
                    folders: Vec::new(),
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let value = match Look::of(&mut self.latest) {
            Err(refusal) => unable(refusal).to_owned(),
            Ok(look) if look.checkable() == 0 => {
                format!("{} direct, none to compare", look.dependencies.len())
            }
            Ok(look) if !look.is_granted_the_network() => {
                format!("{} direct, needs the network", look.dependencies.len())
            }
            Ok(look) => {
                let behind = look.behind(&self.latest).count();
                match look.waiting(&self.latest).next() {
                    Some(_) => format!("{behind}+ outdated"),
                    None => format!("{behind} outdated"),
                }
            }
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        if command_identifier != AGAIN {
            return None;
        }
        self.latest.clear();
        self.panel()
    }

    fn panel(&mut self) -> Option<Panel> {
        let (subtitle, mut blocks) = match Look::of(&mut self.latest) {
            Err(refusal) => (
                needed(refusal).to_owned(),
                vec![chips([unable(refusal).to_owned()])],
            ),
            Ok(look) if look.is_granted_the_network() => {
                (subtitle(&look, &self.latest), listed(&look, &self.latest))
            }
            Ok(look) => (
                "Turn on its network in Settings to compare with npm".to_owned(),
                vec![chips([direct(look.dependencies.len())])],
            ),
        };
        blocks.push(Block::Buttons {
            buttons: vec![Button {
                label: AGAIN_TITLE.to_owned(),
                command_identifier: AGAIN.to_owned(),
            }],
        });
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle),
            blocks,
        })
    }
}

fn subtitle(look: &Look, latest: &BTreeMap<String, Lookup>) -> String {
    let compared = look
        .dependencies
        .iter()
        .filter(|dependency| latest.contains_key(&dependency.name))
        .count();
    format!(
        "{}, {compared} compared with npm",
        direct(look.dependencies.len())
    )
}

fn listed(look: &Look, latest: &BTreeMap<String, Lookup>) -> Vec<Block> {
    let rows: Vec<_> = look
        .behind(latest)
        .take(SHOWN_DEPENDENCIES)
        .map(|(dependency, version)| row(dependency, version))
        .collect();
    let counted = [
        (look.waiting(latest).count(), "left to compare"),
        (look.unknown(latest), "unknown to npm"),
        (
            look.dependencies.len() - look.checkable(),
            "not sent to npm",
        ),
    ];
    let mut labels: Vec<String> = counted
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, said)| format!("{count} {said}"))
        .collect();
    match look.stop {
        Some(Stop::RateLimited) => labels.push("Rate limited".to_owned()),
        Some(Stop::Unreachable) => labels.push("npm did not answer".to_owned()),
        Some(Stop::NotGranted) | None => {}
    }
    if rows.is_empty() {
        labels.insert(0, "None behind a major version".to_owned());
    }
    let mut blocks = Vec::new();
    if !rows.is_empty() {
        blocks.push(Block::Rows { rows });
    }
    if !labels.is_empty() {
        blocks.push(chips(labels));
    }
    blocks
}

fn direct(count: usize) -> String {
    match count {
        1 => "1 direct dependency".to_owned(),
        count => format!("{count} direct dependencies"),
    }
}

fn unable(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotGranted => "Not granted",
        Refusal::NotAllowed => "No package.json",
        Refusal::TooLarge => "Too large",
        Refusal::Failed => "Unreadable",
    }
}

fn needed(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotGranted => "Turn on its files in Settings to read package.json",
        Refusal::NotAllowed => "Link a project at ~/.config/blossom/outdated",
        Refusal::TooLarge => "Its package.json is past 1 MiB or 1000 dependencies of a kind",
        Refusal::Failed => "Its package.json could not be read",
    }
}

fn chips(labels: impl IntoIterator<Item = String>) -> Block {
    Block::Chips {
        chips: labels.into_iter().map(|label| Chip { label }).collect(),
    }
}

blossom_plugin::plugin!(Outdated);
