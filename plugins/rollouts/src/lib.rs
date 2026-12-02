#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod count;
mod entry;
mod limits;
mod prices;
mod window;

use blossom_ledger::{Logs, Period, Span, Tally};
use blossom_plugin::{
    Block, CONTRACT_VERSION, Chip, Contributions, FilesPermission, FolderPermission, Indicator,
    MAXIMUM_INDICATOR_LENGTH, Panel, Permissions, Plugin, PluginManifest, Refusal, clock,
};

use count::Count;
use limits::Limits;
use prices::OPENAI;

const NAME: &str = "Codex usage";
const TOOL: &str = "Codex";
const PATHS: [&str; 2] = ["~/.codex/sessions", "~/.codex/archived_sessions"];
const FOLDER: &str = "sessions";
const CHOSEN: &str = "@sessions";
const FOLDER_TITLE: &str = "Sessions folder of Codex";

enum Reading {
    Refused(Refusal),
    Empty,
    Counted(Box<Counted>),
}

struct Counted {
    tally: Tally,
    limits: Option<Limits>,
    now: i64,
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
            Reading::Counted(counted) => counted.indicator(),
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

impl Counted {
    fn indicator(&self) -> String {
        let today = format!("{} today", self.tally.indicator());
        let limit = self
            .limits
            .as_ref()
            .and_then(|limits| limits.most_used(self.now))
            .map(|limit| format!("{today}, {limit}"));
        limit
            .filter(|value| value.chars().count() <= MAXIMUM_INDICATOR_LENGTH)
            .unwrap_or(today)
    }

    fn blocks(&self) -> Vec<Block> {
        let mut blocks = self
            .limits
            .as_ref()
            .map(|limits| limits.blocks(self.tally.span(), self.now))
            .unwrap_or_default();
        blocks.extend(self.tally.blocks());
        blocks
    }
}

fn panel(period: Period) -> Panel {
    let (subtitle, blocks) = match reading(period) {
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
        Reading::Counted(counted) => (counted.tally.span().described(TOOL), counted.blocks()),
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
    let now = match clock::now() {
        Ok(now) => now,
        Err(refusal) => return Reading::Refused(refusal),
    };
    let mut tally = Tally::new(Span::of(period, now), &OPENAI);
    let logs = found.written_for(&mut tally);
    let (tally, limits) = Count::of(&logs, tally);
    Reading::Counted(Box::new(Counted {
        tally,
        limits,
        now: i64::try_from(now.seconds).unwrap_or(i64::MAX),
    }))
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

blossom_plugin::plugin!(Rollouts);
