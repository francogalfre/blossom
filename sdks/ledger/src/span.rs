use blossom_plugin::Moment;

use crate::day::Day;

#[derive(Clone, Copy, Debug)]
pub struct Span {
    today: Day,
    offset_seconds: i64,
}

impl Span {
    pub fn of(now: Moment) -> Self {
        let offset_seconds = i64::from(now.offset_seconds);
        Self {
            today: Day::containing(
                i64::try_from(now.seconds).unwrap_or(i64::MAX),
                offset_seconds,
            ),
            offset_seconds,
        }
    }

    pub fn start_seconds(self) -> i64 {
        self.today.start_seconds()
    }

    pub fn holds(self, seconds: i64) -> bool {
        self.today.start_seconds() <= seconds && seconds < self.today.end_seconds()
    }

    pub fn day_of(self, seconds: i64) -> Day {
        Day::containing(seconds, self.offset_seconds)
    }

    pub fn local(self, seconds: i64) -> i64 {
        seconds.saturating_add(self.offset_seconds)
    }

    pub fn today(self) -> Day {
        self.today
    }

    pub fn described(self, tool: &str) -> String {
        format!("{tool} today, {}", self.today.long())
    }
}
