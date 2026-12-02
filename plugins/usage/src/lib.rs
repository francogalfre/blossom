#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod count;
mod prices;
mod record;

use blossom_ledger::{Logs, Period, Span, Tally};
use blossom_plugin::{
    Block, CONTRACT_VERSION, Chip, Contributions, FilesPermission, FolderPermission, Indicator,
    Panel, Permissions, Plugin, PluginManifest, Refusal, clock,
};

use count::Count;
use prices::ANTHROPIC;

const NAME: &str = "Usage";
const TOOL: &str = "Claude Code";
const PATHS: [&str; 2] = ["~/.claude/projects", "~/.config/claude/projects"];
const FOLDER: &str = "projects";
const CHOSEN: &str = "@projects";
const FOLDER_TITLE: &str = "Projects folder of Claude Code";

enum Reading {
    Refused(Refusal),
    Empty,
    Counted(Box<Tally>),
}

#[derive(Default)]
struct Usage;

impl Plugin for Usage {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Period::commands(),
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
        let value = match reading(Period::Today) {
            Reading::Refused(Refusal::NotGranted) => "Not granted".to_owned(),
            Reading::Refused(_) | Reading::Empty => "No logs".to_owned(),
            Reading::Counted(tally) => format!("{} today", tally.indicator()),
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        Period::named(command_identifier).map(panel)
    }

    fn panel(&mut self) -> Option<Panel> {
        Some(panel(Period::Today))
    }
}

fn panel(period: Period) -> Panel {
    let (subtitle, blocks) = match reading(period) {
        Reading::Refused(Refusal::NotGranted) => (
            "Turn on its files or choose its folder in Settings to read the logs of Claude Code"
                .to_owned(),
            vec![chips("Not granted")],
        ),
        Reading::Refused(_) | Reading::Empty => (
            "No logs of Claude Code in ~/.claude/projects, ~/.config/claude/projects or its folder"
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

fn reading(period: Period) -> Reading {
    let roots: Vec<&str> = PATHS.into_iter().chain([CHOSEN]).collect();
    let found = match Logs::found(&roots) {
        Ok(found) => found,
        Err(refusal) => return Reading::Refused(refusal),
    };
    if found.is_empty() {
        return Reading::Empty;
    }
    let span = match clock::now() {
        Ok(now) => Span::of(period, now),
        Err(refusal) => return Reading::Refused(refusal),
    };
    let mut tally = Tally::new(span, &ANTHROPIC);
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

blossom_plugin::plugin!(Usage);
