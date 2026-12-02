use std::time::Duration;

pub const TIME_LIMIT: Duration = Duration::from_secs(2);
pub const SHORTEST_ALARM_DELAY: u64 = 60;
pub const LONGEST_ALARM_DELAY: u64 = 86_400;
pub const WAKES_PER_HOUR: usize = 12;
pub const ALERTS_PER_HOUR: usize = 6;
pub const AN_HOUR: u64 = 3_600;

pub fn is_alarm_allowed(moment: u64, at: u64) -> bool {
    at >= moment.saturating_add(SHORTEST_ALARM_DELAY)
        && at <= moment.saturating_add(LONGEST_ALARM_DELAY)
}
