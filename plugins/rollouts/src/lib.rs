#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod count;
mod entry;

use blossom_ledger::{Logs, Span, Tally};
use blossom_plugin::{
    Block, CONTRACT_VERSION, Chip, Contributions, FilesPermission, FolderPermission, Indicator,
    Panel, Permissions, Plugin, PluginManifest, Refusal, clock,
};

use count::Count;

const NAME: &str = "Codex usage";
const TOOL: &str = "Codex";
const PATHS: [&str; 2] = ["~/.codex/sessions", "~/.codex/archived_sessions"];
const FOLDER: &str = "sessions";
const CHOSEN: &str = "@sessions";
const FOLDER_TITLE: &str = "Sessions folder of Codex";

enum Reading {
    Refused(Refusal),
    Empty,
    Counted(Box<Tally>),
}

#[derive(Default)]
struct Rollouts;

impl Plugin for Rollouts {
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
            permissions: Permissions {
                network: None,
                files: Some(FilesPermission {
                    paths: PATHS.iter().map(|path| (*path).to_owned()).collect(),
                    folders: vec![FolderPermission {
                        name: FOLDER.to_owned(),
                        title: FOLDER_TITLE.to_owned(),
                    }],
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let value = match reading() {
            Reading::Refused(Refusal::NotGranted) => "Not granted".to_owned(),
            Reading::Refused(_) | Reading::Empty => "No logs".to_owned(),
            Reading::Counted(tally) => format!("{} today", tally.indicator()),
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn panel(&mut self) -> Option<Panel> {
        Some(panel())
    }
}

fn panel() -> Panel {
    let (subtitle, blocks) = match reading() {
        Reading::Refused(Refusal::NotGranted) => (
            "Turn on its files or choose its folder in Settings to read the logs of Codex"
                .to_owned(),
            vec![chips("Not granted")],
        ),
        Reading::Refused(_) | Reading::Empty => (
            "No logs of Codex in ~/.codex/sessions, ~/.codex/archived_sessions or its folder"
                .to_owned(),
            vec![chips("No logs")],
        ),
        Reading::Counted(tally) => (tally.span().described(TOOL), tally.blocks()),
    };
    Panel {
        title: NAME.to_owned(),
        subtitle: Some(subtitle),
        blocks,
    }
}

fn reading() -> Reading {
    let roots: Vec<&str> = PATHS.into_iter().chain([CHOSEN]).collect();
    let found = match Logs::found(&roots) {
        Ok(found) => found,
        Err(refusal) => return Reading::Refused(refusal),
    };
    if found.is_empty() {
        return Reading::Empty;
    }
    let span = match clock::now() {
        Ok(now) => Span::of(now),
        Err(refusal) => return Reading::Refused(refusal),
    };
    let mut tally = Tally::new(span);
    let logs = found.written_for(&mut tally);
    Reading::Counted(Box::new(Count::of(&logs, tally)))
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

blossom_plugin::plugin!(Rollouts);
