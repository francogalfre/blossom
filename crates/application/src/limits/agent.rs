use blossom_domain::agent::AgentIdentifier;
use blossom_domain::time::EpochMilliseconds;

use super::{LimitWindow, LimitsReading, LimitsSource};

const MOST_WINDOWS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLimits {
    pub agent_identifier: AgentIdentifier,
    pub source: Option<LimitsSource>,
    pub windows: Vec<LimitWindow>,
    pub asked_at: Option<EpochMilliseconds>,
    pub is_reading: bool,
    pub failures: usize,
    pub is_unavailable: bool,
    pub seen_at: Option<EpochMilliseconds>,
    pub has_ended_a_turn: bool,
    pub warned: Vec<LimitWindow>,
}

impl AgentLimits {
    pub fn new(agent_identifier: AgentIdentifier, source: LimitsSource) -> Self {
        Self {
            agent_identifier,
            source: Some(source),
            windows: Vec::new(),
            asked_at: None,
            is_reading: false,
            failures: 0,
            is_unavailable: false,
            seen_at: None,
            has_ended_a_turn: false,
            warned: Vec::new(),
        }
    }

    pub fn ask(&mut self, at: EpochMilliseconds) {
        self.asked_at = Some(at);
        self.is_reading = true;
        self.has_ended_a_turn = false;
    }

    pub fn see(&mut self, at: EpochMilliseconds, has_ended_a_turn: bool) {
        self.seen_at = Some(at);
        self.is_unavailable = false;
        self.has_ended_a_turn = self.has_ended_a_turn || has_ended_a_turn;
    }

    pub fn record(
        &mut self,
        reading: LimitsReading,
        at: EpochMilliseconds,
        threshold: Option<u8>,
    ) -> Option<LimitWindow> {
        self.is_reading = false;
        self.warned.retain(|window| !window.has_reset_by(at));
        match reading {
            LimitsReading::Read(mut windows) => {
                self.failures = 0;
                windows.retain(|window| !window.has_reset_by(at));
                windows.sort_by_key(|window| window.window_minutes);
                windows.truncate(MOST_WINDOWS);
                self.windows = windows;
            }
            LimitsReading::Unavailable => {
                self.failures = 0;
                self.is_unavailable = true;
                self.windows.clear();
            }
            LimitsReading::Failed => {
                self.failures += 1;
                self.windows.retain(|window| !window.has_reset_by(at));
                return None;
            }
        }
        let threshold = threshold?;
        let crossed: Vec<LimitWindow> = self
            .windows
            .iter()
            .filter(|window| window.used_percent >= threshold)
            .filter(|window| {
                !self
                    .warned
                    .iter()
                    .any(|warned| warned.is_the_same_window(window))
            })
            .cloned()
            .collect();
        self.warned.extend(crossed.iter().cloned());
        crossed.into_iter().max_by_key(|window| window.used_percent)
    }
}
