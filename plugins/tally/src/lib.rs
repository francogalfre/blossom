#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, Indicator, Logo, Panel,
    Permissions, Plugin, PluginManifest, Row,
};

const ADD: &str = "add";
const RESET: &str = "reset";
const FOUR_BARS: &str = "M4 4h2v16H4zM9 4h2v16H9zM14 4h2v16h-2zM19 4h2v16h-2z";
const MARKS_IN_A_GROUP: u32 = 5;
const MOST_MARKS_DRAWN: u32 = 100;

#[derive(Default)]
struct Tally {
    count: u32,
}

impl Plugin for Tally {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Tally".to_owned(),
            logo: Some(Logo::Path(FOUR_BARS.to_owned())),
            contributions: Contributions {
                has_indicator: true,
                commands: vec![
                    Command {
                        command_identifier: ADD.to_owned(),
                        title: "Add one".to_owned(),
                    },
                    Command {
                        command_identifier: RESET.to_owned(),
                        title: "Start again".to_owned(),
                    },
                ],
                has_panel: true,
            },
            permissions: Permissions::default(),
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        (self.count > 0).then(|| Indicator {
            label: "Tally".to_owned(),
            value: self.count.to_string(),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        match command_identifier {
            ADD => {
                self.count = self.count.saturating_add(1);
                None
            }
            RESET => {
                self.count = 0;
                self.panel()
            }
            _ => None,
        }
    }

    fn panel(&mut self) -> Option<Panel> {
        Some(Panel {
            title: "Tally".to_owned(),
            subtitle: Some("Counted since Blossom started".to_owned()),
            blocks: vec![
                Block::Rows {
                    rows: vec![Row {
                        title: "Count".to_owned(),
                        subtitle: None,
                        value: Some(self.count.to_string()),
                        status: None,
                    }],
                },
                Block::Chips {
                    chips: vec![Chip {
                        label: "Kept in memory".to_owned(),
                    }],
                },
                Block::Code { text: self.marks() },
                Block::Buttons {
                    buttons: vec![
                        Button {
                            label: "Add one".to_owned(),
                            command_identifier: ADD.to_owned(),
                        },
                        Button {
                            label: "Start again".to_owned(),
                            command_identifier: RESET.to_owned(),
                        },
                    ],
                },
            ],
        })
    }
}

impl Tally {
    fn marks(&self) -> String {
        if self.count == 0 {
            return "nothing counted yet".to_owned();
        }
        let drawn = self.count.min(MOST_MARKS_DRAWN);
        let groups = (drawn / MARKS_IN_A_GROUP) as usize;
        let rest = (drawn % MARKS_IN_A_GROUP) as usize;
        let mut marks = vec!["|".repeat(MARKS_IN_A_GROUP as usize); groups];
        if rest > 0 {
            marks.push("|".repeat(rest));
        }
        if self.count > drawn {
            marks.push(format!("and {} more", self.count - drawn));
        }
        marks.join(" ")
    }
}

blossom_plugin::plugin!(Tally);
