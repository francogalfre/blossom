use blossom_plugin::Moment;

use crate::day::Day;
use crate::period::Period;

#[derive(Clone, Copy, Debug)]
pub struct Span {
    period: Period,
    first: Day,
    today: Day,
    offset_seconds: i64,
}

impl Span {
    pub fn of(period: Period, now: Moment) -> Self {
        let offset_seconds = i64::from(now.offset_seconds);
        let today = Day::containing(
            i64::try_from(now.seconds).unwrap_or(i64::MAX),
            offset_seconds,
        );
        Self {
            period,
            first: today.earlier(period.days_before_today(today.date().day)),
            today,
            offset_seconds,
        }
    }

    pub fn period(self) -> Period {
        self.period
    }

    pub fn start_seconds(self) -> i64 {
        self.first.start_seconds()
    }

    pub fn holds(self, seconds: i64) -> bool {
        self.first.start_seconds() <= seconds && seconds < self.today.end_seconds()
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

    pub fn days(self) -> Vec<Day> {
        let count = (self.today.date().days() - self.first.date().days()).max(0);
        (0..=count)
            .rev()
            .map(|days| self.today.earlier(days))
            .collect()
    }

    pub fn described(self, tool: &str) -> String {
        match self.period {
            Period::Today => format!("{tool} today, {}", self.today.long()),
            Period::Week => format!("{tool} in the last 7 days, to {}", self.today.long()),
            Period::Month => format!(
                "{tool} in {} {}",
                self.today.date().month_name(),
                self.today.date().year
            ),
        }
    }
}
