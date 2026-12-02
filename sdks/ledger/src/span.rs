use blossom_plugin::Moment;

use crate::day::Day;

#[derive(Clone, Copy, Debug)]
pub struct Span {
    today: Day,
}

impl Span {
    pub fn of(now: Moment) -> Self {
        Self {
            today: Day::containing(
                i64::try_from(now.seconds).unwrap_or(i64::MAX),
                i64::from(now.offset_seconds),
            ),
        }
    }

    pub fn start_seconds(self) -> i64 {
        self.today.start_seconds()
    }

    pub fn holds(self, seconds: i64) -> bool {
        self.today.start_seconds() <= seconds && seconds < self.today.end_seconds()
    }

    pub fn described(self, tool: &str) -> String {
        format!("{tool} today, {}", self.today.long())
    }
}
