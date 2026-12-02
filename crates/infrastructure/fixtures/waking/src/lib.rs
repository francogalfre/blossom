#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use blossom_plugin::second::{
    Alert, Block, CONTRACT_VERSION, Indicator, Panel, Permissions, Plugin, PluginManifest,
    TimedRow, Timer,
};
use blossom_plugin::{Command, Contributions, Refusal, Row, alarm, clock, storage};

const COMMANDS: [&str; 5] = ["arm", "soon", "clear", "keep", "flood"];
const KEPT: &str = "kept by waking";
const FLOOD: usize = 4097;
const ALARM_DELAY: u64 = 60;
const TOO_SOON: u64 = 1;
const COUNTDOWN: u64 = 600;

#[derive(Default)]
struct Waking;

impl Plugin for Waking {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Waking".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: COMMANDS
                    .iter()
                    .map(|command| Command {
                        command_identifier: (*command).to_owned(),
                        title: (*command).to_owned(),
                    })
                    .collect(),
                has_panel: true,
            },
            permissions: Permissions {
                alerts: true,
                ..Permissions::default()
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: "Kept".to_owned(),
            value: match storage::recall() {
                Ok(text) if text.is_empty() => "nothing".to_owned(),
                Ok(text) => text,
                Err(refusal) => word(refusal).to_owned(),
            },
            timer: Some(Timer::Until(now() + COUNTDOWN)),
        })
    }

    fn command(&mut self, command_identifier: &str) -> Option<Panel> {
        let outcome = match command_identifier {
            "arm" => alarm::set(now() + ALARM_DELAY),
            "soon" => alarm::set(now() + TOO_SOON),
            "clear" => alarm::clear(),
            "keep" => storage::remember(KEPT),
            _ => storage::remember(&"x".repeat(FLOOD)),
        };
        Some(Panel {
            title: command_identifier.to_owned(),
            subtitle: None,
            blocks: vec![Block::Rows {
                rows: vec![Row {
                    title: command_identifier.to_owned(),
                    subtitle: None,
                    value: Some(outcome.map_or_else(word, |()| "done").to_owned()),
                    status: None,
                }],
            }],
        })
    }

    fn panel(&mut self) -> Option<Panel> {
        Some(Panel {
            title: "Waking".to_owned(),
            subtitle: None,
            blocks: vec![Block::Timers {
                timers: vec![TimedRow {
                    title: "Since".to_owned(),
                    subtitle: None,
                    timer: Timer::Since(now()),
                }],
            }],
        })
    }

    fn wake(&mut self) -> Option<Alert> {
        Some(Alert {
            title: "Woken".to_owned(),
            detail: storage::recall().ok().filter(|text| !text.is_empty()),
        })
    }
}

fn now() -> u64 {
    clock::now().map_or(0, |moment| moment.seconds)
}

fn word(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotGranted => "not granted",
        Refusal::NotAllowed => "not allowed",
        Refusal::TooLarge => "too large",
        Refusal::Failed => "failed",
    }
}

blossom_plugin::plugin!(Waking, second);
