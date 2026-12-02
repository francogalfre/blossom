pub(crate) const SECONDS_IN_A_DAY: i64 = 86_400;
const SECONDS_IN_AN_HOUR: i64 = 3_600;
const SECONDS_IN_A_MINUTE: i64 = 60;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS_FROM_THURSDAY: [&str; 7] = [
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
];
const DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970: i64 = 719_468;
const DAYS_IN_FOUR_HUNDRED_YEARS: i64 = 146_097;
const TIMESTAMP_FIELD: &str = "\"timestamp\":\"";
const TIMESTAMP_LENGTH: usize = 19;
pub const SHORTEST_STAMP: usize = TIMESTAMP_FIELD.len() + TIMESTAMP_LENGTH;
const TIMESTAMP_SEPARATORS: [(usize, u8); 5] =
    [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

impl Date {
    pub fn of(days: i64) -> Self {
        let shifted = days + DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970;
        let era = shifted.div_euclid(DAYS_IN_FOUR_HUNDRED_YEARS);
        let day_of_era = shifted.rem_euclid(DAYS_IN_FOUR_HUNDRED_YEARS);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        let month = if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        };
        Self {
            year: year_of_era + era * 400 + i64::from(month <= 2),
            month,
            day,
        }
    }

    pub fn days(self) -> i64 {
        let year = self.year - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let month_from_march = (self.month + 9) % 12;
        let day_of_year = (153 * month_from_march + 2) / 5 + self.day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * DAYS_IN_FOUR_HUNDRED_YEARS + day_of_era - DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970
    }

    pub fn month_name(self) -> &'static str {
        MONTHS[(self.month - 1).clamp(0, 11) as usize]
    }

    pub fn weekday(self) -> &'static str {
        WEEKDAYS_FROM_THURSDAY[self.days().rem_euclid(7) as usize]
    }
}

pub fn stamped(line: &str) -> Option<i64> {
    let start = line.rfind(TIMESTAMP_FIELD)? + TIMESTAMP_FIELD.len();
    seconds(line.get(start..)?)
}

pub fn seconds(timestamp: &str) -> Option<i64> {
    let time = timestamp.get(..TIMESTAMP_LENGTH)?;
    let is_a_time = time.bytes().enumerate().all(|(index, byte)| {
        match TIMESTAMP_SEPARATORS.iter().find(|(at, _)| *at == index) {
            Some((_, separator)) => byte == *separator,
            None => byte.is_ascii_digit(),
        }
    });
    if !is_a_time {
        return None;
    }
    let number = |from: usize, to: usize| time[from..to].parse::<i64>().ok();
    let date = Date {
        year: number(0, 4)?,
        month: number(5, 7)?,
        day: number(8, 10)?,
    };
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let is_valid = (1..=12).contains(&date.month)
        && (1..=31).contains(&date.day)
        && hour < 24
        && minute < 60
        && second < 61;
    is_valid.then(|| {
        date.days() * SECONDS_IN_A_DAY
            + hour * SECONDS_IN_AN_HOUR
            + minute * SECONDS_IN_A_MINUTE
            + second
    })
}

pub fn clock(seconds: i64) -> String {
    let within = seconds.rem_euclid(SECONDS_IN_A_DAY);
    format!(
        "{:02}:{:02}",
        within / SECONDS_IN_AN_HOUR,
        within % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE
    )
}
