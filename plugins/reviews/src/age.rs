use std::ops::{Range, RangeInclusive};

const TIMESTAMP_LENGTH: usize = 20;
const SEPARATORS: [(usize, u8); 6] = [
    (4, b'-'),
    (7, b'-'),
    (10, b'T'),
    (13, b':'),
    (16, b':'),
    (19, b'Z'),
];
const YEARS: RangeInclusive<i64> = 1970..=9999;
const MONTHS: RangeInclusive<i64> = 1..=12;
const DAYS: RangeInclusive<i64> = 1..=31;
const HOURS: RangeInclusive<i64> = 0..=23;
const MINUTES: RangeInclusive<i64> = 0..=59;
const MINUTE_SECONDS: u64 = 60;
const HOUR_SECONDS: u64 = 60 * MINUTE_SECONDS;
const DAY_SECONDS: u64 = 24 * HOUR_SECONDS;
const TOLERATED_AHEAD_SECONDS: u64 = 5 * MINUTE_SECONDS;

pub(crate) fn seconds_of(timestamp: &str) -> Option<u64> {
    let bytes = timestamp.as_bytes();
    let has_its_shape = bytes.len() == TIMESTAMP_LENGTH
        && bytes.iter().enumerate().all(|(index, byte)| {
            match SEPARATORS.iter().find(|(position, _)| *position == index) {
                Some((_, separator)) => byte == separator,
                None => byte.is_ascii_digit(),
            }
        });
    if !has_its_shape {
        return None;
    }
    let number = |range: Range<usize>| timestamp.get(range)?.parse::<i64>().ok();
    let year = number(0..4).filter(|year| YEARS.contains(year))?;
    let month = number(5..7).filter(|month| MONTHS.contains(month))?;
    let day = number(8..10).filter(|day| DAYS.contains(day))?;
    let hour = number(11..13).filter(|hour| HOURS.contains(hour))?;
    let minute = number(14..16).filter(|minute| MINUTES.contains(minute))?;
    let second = number(17..19).filter(|second| MINUTES.contains(second))?;
    let days = days_since_1970(year, month, day);
    let seconds = days * DAY_SECONDS as i64
        + hour * HOUR_SECONDS as i64
        + minute * MINUTE_SECONDS as i64
        + second;
    u64::try_from(seconds).ok()
}

pub(crate) fn phrase(updated_seconds: u64, now_seconds: u64) -> Option<String> {
    if updated_seconds > now_seconds.saturating_add(TOLERATED_AHEAD_SECONDS) {
        return None;
    }
    let elapsed = now_seconds.saturating_sub(updated_seconds);
    let (count, unit) = match elapsed {
        elapsed if elapsed < MINUTE_SECONDS => return Some("updated just now".to_owned()),
        elapsed if elapsed < HOUR_SECONDS => (elapsed / MINUTE_SECONDS, "minute"),
        elapsed if elapsed < DAY_SECONDS => (elapsed / HOUR_SECONDS, "hour"),
        elapsed => (elapsed / DAY_SECONDS, "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    Some(format!("updated {count} {unit}{plural} ago"))
}

fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
