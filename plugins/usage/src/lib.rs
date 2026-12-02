#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod count;
mod day;
mod logs;
mod record;
mod tokens;

use blossom_plugin::{
    Block, CONTRACT_VERSION, Chip, Contributions, FilesPermission, FolderPermission, Indicator,
    MAXIMUM_TEXT_LENGTH, Meter, Panel, Permissions, Plugin, PluginManifest, Progress, Refusal,
    clock, text,
};

use count::Count;
use day::Day;
use logs::{FOLDER, Logs, PATHS};

const NAME: &str = "Usage";
const FOLDER_TITLE: &str = "Projects folder of Claude Code";
const SHOWN_PROJECTS: usize = 20;
const UNNAMED: &str = "A project with no readable name";

enum Reading {
    Refused(Refusal),
    Empty,
    Counted(Day, Count),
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
            Reading::Counted(_, count) => format!(
                "{}{} today",
                shortened(count.total.total()),
                partial_mark(&count)
            ),
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn panel(&mut self) -> Option<Panel> {
        let (subtitle, blocks) = match reading() {
            Reading::Refused(Refusal::NotGranted) => (
                "Turn on its files or choose its folder in Settings to read the logs of Claude Code"
                    .to_owned(),
                vec![chips(["Not granted".to_owned()])],
            ),
            Reading::Refused(_) | Reading::Empty => (
                "No logs of Claude Code in ~/.claude/projects, ~/.config/claude/projects or its folder"
                    .to_owned(),
                vec![chips(["No logs".to_owned()])],
            ),
            Reading::Counted(day, count) => (
                format!("Claude Code today, {}", day.long()),
                counted(&count),
            ),
        };
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle),
            blocks,
        })
    }
}

fn reading() -> Reading {
    let found = match Logs::found() {
        Ok(found) => found,
        Err(refusal) => return Reading::Refused(refusal),
    };
    if found.logs.is_empty() {
        return Reading::Empty;
    }
    let day = match clock::now() {
        Ok(now) => Day::today(now),
        Err(refusal) => return Reading::Refused(refusal),
    };
    let mut count = Count::of(&found.logs, day);
    count.is_partial |= found.is_partial;
    Reading::Counted(day, count)
}

fn counted(count: &Count) -> Vec<Block> {
    let mut projects: Vec<(&String, &u64)> = count.projects.iter().collect();
    projects.sort_by_key(|(_, used)| std::cmp::Reverse(**used));
    let total = count.total.total();
    let meters: Vec<Meter> = projects
        .into_iter()
        .take(SHOWN_PROJECTS)
        .map(|(project, used)| Meter {
            label: text::line(project, MAXIMUM_TEXT_LENGTH).unwrap_or_else(|| UNNAMED.to_owned()),
            value: Some(shortened(*used)),
            progress: Some(Progress {
                completed: (*used).min(total),
                total: total.max(1),
            }),
        })
        .collect();
    let mut labels = vec![
        format!("Input {}", shortened(count.total.input)),
        format!("Output {}", shortened(count.total.output)),
        format!("Cache written {}", shortened(count.total.cache_written)),
        format!("Cache read {}", shortened(count.total.cache_read)),
    ];
    if count.is_partial {
        labels.push("Some logs read in part".to_owned());
    }
    let mut blocks = Vec::new();
    if !meters.is_empty() {
        blocks.push(Block::Meters { meters });
    }
    blocks.push(chips(labels));
    blocks
}

fn chips(labels: impl IntoIterator<Item = String>) -> Block {
    Block::Chips {
        chips: labels.into_iter().map(|label| Chip { label }).collect(),
    }
}

fn partial_mark(count: &Count) -> &'static str {
    if count.is_partial { "+" } else { "" }
}

fn shortened(count: u64) -> String {
    let scaled = |divisor: f64, unit: &str| format!("{:.1}{unit}", count as f64 / divisor);
    match count {
        999_950_000.. => scaled(1_000_000_000.0, "B"),
        999_950.. => scaled(1_000_000.0, "M"),
        1_000.. => scaled(1_000.0, "k"),
        _ => count.to_string(),
    }
}

blossom_plugin::plugin!(Usage);
