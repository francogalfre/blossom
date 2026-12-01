#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod budget;
mod outcome;
mod release;
mod tool;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Command, Contributions, Indicator, MAXIMUM_INDICATOR_LENGTH,
    NetworkPermission, Panel, Permissions, Plugin, PluginManifest, Row, clock,
};

use budget::Budget;
use outcome::Outcome;
use tool::{HOST, TOOLS};

const NAME: &str = "Releases";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";
const ASKS_BEFORE_READING_AGAIN: u32 = 30;

#[derive(Default)]
struct Releases {
    reading: Option<Vec<Outcome>>,
    asks_since_reading: u32,
    budget: Option<Budget>,
}

impl Plugin for Releases {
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
                }),
                files: None,
            },
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        if self.reading.is_none() || self.asks_since_reading >= ASKS_BEFORE_READING_AGAIN {
            self.read();
        }
        self.asks_since_reading += 1;
        Some(Indicator {
            label: NAME.to_owned(),
            value: summary(self.reading.as_deref().unwrap_or_default()),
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
        let outcomes = match &self.reading {
            Some(outcomes) => outcomes,
            None => self.read(),
        };
        let subtitle = if outcomes.contains(&Outcome::NotChecked) {
            "Turn on its network in Settings to check"
        } else if outcomes.contains(&Outcome::RateLimited) {
            "GitHub answers 60 requests an hour without an account; Refresh later"
        } else {
            "The latest release of each, as GitHub dates it"
        };
        let rows = TOOLS
            .iter()
            .zip(outcomes)
            .map(|(tool, outcome)| Row {
                title: tool.name.to_owned(),
                subtitle: Some(match outcome {
                    Outcome::Released {
                        date: Some(date), ..
                    } => format!("{}, {date}", tool.repository),
                    _ => tool.repository.to_owned(),
                }),
                value: Some(outcome.label().to_owned()),
            })
            .collect();
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle.to_owned()),
            blocks: vec![
                Block::Rows { rows },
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

impl Releases {
    fn read(&mut self) -> &[Outcome] {
        let mut outcomes: Vec<Outcome> = Vec::new();
        for tool in &TOOLS {
            let outcome = match outcomes.last() {
                Some(last) if last.stops_the_reading() => last.clone(),
                _ if self.is_out_of_requests() => Outcome::RateLimited,
                _ => {
                    let (outcome, budget) = Outcome::of(tool);
                    self.budget = budget.or(self.budget);
                    outcome
                }
            };
            outcomes.push(outcome);
        }
        self.asks_since_reading = 0;
        self.reading.insert(outcomes)
    }

    fn is_out_of_requests(&self) -> bool {
        let Some(budget) = self.budget else {
            return false;
        };
        clock::now().is_ok_and(|now| budget.is_spent_at(now.seconds))
    }
}

fn summary(outcomes: &[Outcome]) -> String {
    let mut released = TOOLS
        .iter()
        .zip(outcomes)
        .filter_map(|(tool, outcome)| match outcome {
            Outcome::Released { version, date } => Some((tool.name, version, date)),
            _ => None,
        });
    let newest = released
        .clone()
        .filter_map(|(name, version, date)| Some((date.as_deref()?, name, version)))
        .max_by_key(|(date, ..)| *date);
    if outcomes.contains(&Outcome::NotChecked) {
        "Needs the network".to_owned()
    } else if outcomes.contains(&Outcome::RateLimited) {
        "Rate limited".to_owned()
    } else if let Some((date, name, version)) = newest {
        fitted([
            format!("{name} {version}, {date}"),
            format!("{name} {version}"),
            version.clone(),
        ])
    } else if let Some((name, version, _)) = released.next() {
        fitted([format!("{name} {version}"), version.clone()])
    } else {
        "Nothing read".to_owned()
    }
}

fn fitted<const COUNT: usize>(candidates: [String; COUNT]) -> String {
    candidates
        .into_iter()
        .find(|candidate| candidate.len() <= MAXIMUM_INDICATOR_LENGTH)
        .unwrap_or_default()
}

blossom_plugin::plugin!(Releases);
