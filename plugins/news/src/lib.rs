#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod front;
mod item;
mod story;
mod unread;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, Indicator,
    MAXIMUM_INDICATOR_LENGTH, MAXIMUM_TEXT_LENGTH, NetworkPermission, Panel, Permissions, Plugin,
    PluginManifest, Row, text,
};

use front::Front;
use item::{HOST, Item};
use unread::Unread;

const NAME: &str = "News";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";
const NO_STORIES: &str = "No stories";
const UNREADABLE_STORY: &str = "A story that could not be read";
const STORY_NOT_READ: &str = "A story not read yet";

#[derive(Default)]
struct News {
    front: Front,
}

impl Plugin for News {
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
        let value = match self.front.look() {
            Err(unread) => unable(&unread).to_owned(),
            Ok(()) => match self.front.shown().next() {
                None => NO_STORIES.to_owned(),
                Some(None) => "Unreachable".to_owned(),
                Some(Some(item)) => title(item, MAXIMUM_INDICATOR_LENGTH)
                    .unwrap_or_else(|| "No readable headline".to_owned()),
            },
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        (command_identifier == REFRESH)
            .then(|| self.panel())
            .flatten()
    }

    fn panel(&mut self) -> Option<Panel> {
        let (subtitle, block) = match self.front.look() {
            Err(Unread::NotGranted) => (
                "Turn on its network in Settings to read",
                chips(unable(&Unread::NotGranted)),
            ),
            Err(unread) => ("The front page could not be read", chips(unable(&unread))),
            Ok(()) => {
                let rows: Vec<Row> = self.front.shown().map(row).collect();
                match rows.is_empty() {
                    true => ("The front page of Hacker News", chips(NO_STORIES)),
                    false => ("The front page of Hacker News", Block::Rows { rows }),
                }
            }
        };
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle.to_owned()),
            blocks: vec![
                block,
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

fn row(item: Option<&Item>) -> Row {
    let (title, value) = match item {
        None => (STORY_NOT_READ.to_owned(), None),
        Some(item) => match (title(item, MAXIMUM_TEXT_LENGTH), item) {
            (Some(title), Item::Story(story)) => (title, story.score().map(points)),
            _ => (UNREADABLE_STORY.to_owned(), None),
        },
    };
    Row {
        title,
        subtitle: None,
        value,
        status: None,
    }
}

fn title(item: &Item, length: usize) -> Option<String> {
    match item {
        Item::Story(story) => text::line(story.title()?, length),
        Item::Unreadable => None,
    }
}

fn points(score: u64) -> String {
    match score {
        1 => "1 point".to_owned(),
        score => format!("{score} points"),
    }
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

fn unable(unread: &Unread) -> &'static str {
    match unread {
        Unread::NotGranted => "Needs the network",
        Unread::Unreachable => "Unreachable",
        Unread::Unreadable => "Unreadable",
    }
}

blossom_plugin::plugin!(News);
