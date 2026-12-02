use blossom_ledger::{Span, clock};
use blossom_plugin::{Meter, Progress};

const MINUTES_IN_AN_HOUR: i64 = 60;
const MINUTES_IN_A_DAY: i64 = 1_440;
const MOST_PERCENT: f64 = 1_000.0;
const WHOLE: u64 = 100;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Window {
    pub(crate) minutes: Option<i64>,
    pub(crate) used_percent: f64,
    pub(crate) resets_at: Option<i64>,
}

impl Window {
    pub(crate) fn percent(self) -> Option<u64> {
        (0.0..=MOST_PERCENT)
            .contains(&self.used_percent)
            .then(|| self.used_percent.round() as u64)
    }

    pub(crate) fn has_reset(self, now: i64) -> bool {
        self.resets_at.is_some_and(|resets_at| resets_at <= now)
    }

    pub(crate) fn name(self) -> String {
        match self.minutes.filter(|minutes| *minutes > 0) {
            Some(minutes) if minutes % MINUTES_IN_A_DAY == 0 => {
                counted(minutes / MINUTES_IN_A_DAY, "day")
            }
            Some(minutes) if minutes % MINUTES_IN_AN_HOUR == 0 => {
                counted(minutes / MINUTES_IN_AN_HOUR, "hour")
            }
            Some(minutes) => counted(minutes, "minute"),
            None => "A window of unknown length".to_owned(),
        }
    }

    pub(crate) fn meter(self, span: Span, now: i64) -> Option<Meter> {
        let percent = self.percent()?;
        let label = format!("{} limit", self.name());
        if self.has_reset(now) {
            return Some(Meter {
                label,
                value: self
                    .resets_at
                    .map(|resets_at| format!("Reset at {}", moment(span, resets_at))),
                progress: None,
            });
        }
        let value = match self.resets_at {
            Some(resets_at) => format!("{percent}% used, resets {}", moment(span, resets_at)),
            None => format!("{percent}% used"),
        };
        Some(Meter {
            label,
            value: Some(value),
            progress: Some(Progress {
                completed: percent.min(WHOLE),
                total: WHOLE,
            }),
        })
    }
}

pub(crate) fn moment(span: Span, seconds: i64) -> String {
    let day = span.day_of(seconds);
    let time = clock(span.local(seconds));
    match day == span.today() {
        true => time,
        false => format!("{} {} {time}", day.date().day, day.date().month_name()),
    }
}

fn counted(count: i64, unit: &str) -> String {
    match count {
        1 => format!("1 {unit}"),
        _ => format!("{count} {unit}s"),
    }
}
