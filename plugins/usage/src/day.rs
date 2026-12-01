use blossom_plugin::Moment;

const SECONDS_IN_A_DAY: i64 = 86_400;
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
const DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970: i64 = 719_468;
const DAYS_IN_FOUR_HUNDRED_YEARS: i64 = 146_097;

#[derive(Clone, Copy)]
pub(crate) struct Day {
    date: Date,
    start_seconds: i64,
}

#[derive(Clone, Copy)]
struct Date {
    year: i64,
    month: usize,
    day: i64,
}

impl Day {
    pub(crate) fn today(now: Moment) -> Self {
        let offset = i64::from(now.offset_seconds);
        let local = i64::try_from(now.seconds)
            .unwrap_or(i64::MAX)
            .saturating_add(offset);
        let local_midnight = local.div_euclid(SECONDS_IN_A_DAY) * SECONDS_IN_A_DAY;
        Self {
            date: Date::of(local.div_euclid(SECONDS_IN_A_DAY)),
            start_seconds: local_midnight - offset,
        }
    }

    pub(crate) fn start_seconds(self) -> i64 {
        self.start_seconds
    }

    pub(crate) fn start(self) -> String {
        timestamp(self.start_seconds)
    }

    pub(crate) fn end(self) -> String {
        timestamp(self.start_seconds.saturating_add(SECONDS_IN_A_DAY))
    }

    pub(crate) fn long(self) -> String {
        format!(
            "{} {} {}",
            self.date.day,
            MONTHS[self.date.month - 1],
            self.date.year
        )
    }
}

impl Date {
    fn of(days: i64) -> Self {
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
            month: month as usize,
            day,
        }
    }
}

fn timestamp(seconds: i64) -> String {
    let date = Date::of(seconds.div_euclid(SECONDS_IN_A_DAY));
    let within = seconds.rem_euclid(SECONDS_IN_A_DAY);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        date.year,
        date.month,
        date.day,
        within / SECONDS_IN_AN_HOUR,
        within % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE,
        within % SECONDS_IN_A_MINUTE
    )
}
