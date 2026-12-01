#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod budget;
mod outcome;
mod release;
mod tool;

use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, Indicator, Link,
    MAXIMUM_INDICATOR_LENGTH, NetworkPermission, Panel, Permissions, Plugin, PluginManifest, Row,
    Setting, clock,
};

use budget::Budget;
use outcome::Outcome;
use tool::{DEFAULT_REPOSITORIES, HOST, PAGES, REPOSITORIES, Tool};

const NAME: &str = "Releases";
const REFRESH: &str = "refresh";
const REFRESH_TITLE: &str = "Refresh";
const ASKS_BEFORE_READING_AGAIN: u32 = 30;
const REPOSITORIES_TITLE: &str = "Repositories";
const NO_REPOSITORY: &str = "No repository";
const REPOSITORIES_HELP: &str = "Up to three owner/name on GitHub, separated by spaces";

#[derive(Default)]
struct Releases {
    reading: Option<Vec<(Tool, Outcome)>>,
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
                    hosts: vec![HOST.to_owned(), PAGES.to_owned()],
                    sends: Vec::new(),
                    credentials: Vec::new(),
                    sends_with_credential: Vec::new(),
                }),
                files: None,
            },
            settings: vec![Setting {
                key: REPOSITORIES.to_owned(),
                title: REPOSITORIES_TITLE.to_owned(),
                help: Some(REPOSITORIES_HELP.to_owned()),
                default: DEFAULT_REPOSITORIES.to_owned(),
            }],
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
        let reading = match &self.reading {
            Some(reading) => reading,
            None => self.read(),
        };
        let has = |wanted: &Outcome| reading.iter().any(|(_, outcome)| outcome == wanted);
        let subtitle = if reading.is_empty() {
            "Name up to three repositories in Settings"
        } else if has(&Outcome::NotChecked) {
            "Turn on its network in Settings to check"
        } else if has(&Outcome::RateLimited) {
            "GitHub answers 60 requests an hour without an account; Refresh later"
        } else {
            "The latest release of each, as GitHub dates it"
        };
        let rows: Vec<Row> = reading
            .iter()
            .map(|(tool, outcome)| Row {
                title: tool.name.clone(),
                subtitle: Some(match outcome {
                    Outcome::Released {
                        date: Some(date), ..
                    } => format!("{}, {date}", tool.repository),
                    _ => tool.repository.clone(),
                }),
                value: Some(outcome.label().to_owned()),
                status: None,
            })
            .collect();
        let links: Vec<Link> = reading
            .iter()
            .filter(|_| !has(&Outcome::NotChecked))
            .map(|(tool, _)| Link {
                label: format!("The latest release of {}", tool.name),
                url: tool.page(),
            })
            .collect();
        let listed = if rows.is_empty() {
            Block::Chips {
                chips: vec![Chip {
                    label: NO_REPOSITORY.to_owned(),
                }],
            }
        } else {
            Block::Rows { rows }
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
            subtitle: Some(subtitle.to_owned()),
            blocks,
        })
    }
}

impl Releases {
    fn read(&mut self) -> &[(Tool, Outcome)] {
        let mut reading: Vec<(Tool, Outcome)> = Vec::new();
        for tool in Tool::chosen() {
            let outcome = match reading.last() {
                Some((_, last)) if last.stops_the_reading() => last.clone(),
                _ if self.is_out_of_requests() => Outcome::RateLimited,
                _ => {
                    let (outcome, budget) = Outcome::of(&tool);
                    self.budget = budget.or(self.budget);
                    outcome
                }
            };
            reading.push((tool, outcome));
        }
        self.asks_since_reading = 0;
        self.reading.insert(reading)
    }

    fn is_out_of_requests(&self) -> bool {
        let Some(budget) = self.budget else {
            return false;
        };
        clock::now().is_ok_and(|now| budget.is_spent_at(now.seconds))
    }
}

fn summary(reading: &[(Tool, Outcome)]) -> String {
    let has = |wanted: &Outcome| reading.iter().any(|(_, outcome)| outcome == wanted);
    let mut released = reading.iter().filter_map(|(tool, outcome)| match outcome {
        Outcome::Released { version, date } => Some((tool.name.as_str(), version, date)),
        _ => None,
    });
    let newest = released
        .clone()
        .filter_map(|(name, version, date)| Some((date.as_deref()?, name, version)))
        .max_by_key(|(date, ..)| *date);
    if reading.is_empty() {
        NO_REPOSITORY.to_owned()
    } else if has(&Outcome::NotChecked) {
        "Needs the network".to_owned()
    } else if has(&Outcome::RateLimited) {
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
