use crate::date::{Date, SECONDS_IN_A_DAY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    date: Date,
    start_seconds: i64,
}

impl Day {
    pub fn containing(seconds: i64, offset_seconds: i64) -> Self {
        let local = seconds.saturating_add(offset_seconds);
        let days = local.div_euclid(SECONDS_IN_A_DAY);
        Self {
            date: Date::of(days),
            start_seconds: (days * SECONDS_IN_A_DAY).saturating_sub(offset_seconds),
        }
    }

    pub fn start_seconds(self) -> i64 {
        self.start_seconds
    }

    pub fn end_seconds(self) -> i64 {
        self.start_seconds.saturating_add(SECONDS_IN_A_DAY)
    }

    pub fn date(self) -> Date {
        self.date
    }

    pub fn earlier(self, days: i64) -> Self {
        Self {
            date: Date::of(self.date.days() - days),
            start_seconds: self.start_seconds - days * SECONDS_IN_A_DAY,
        }
    }

    pub fn long(self) -> String {
        format!(
            "{} {} {}",
            self.date.day,
            self.date.month_name(),
            self.date.year
        )
    }

    pub fn named(self) -> String {
        format!(
            "{} {} {}",
            self.date.weekday(),
            self.date.day,
            self.date.month_name()
        )
    }
}
