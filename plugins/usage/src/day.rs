const SECONDS_IN_A_DAY: u64 = 86_400;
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
const SHORT_MONTH_LENGTH: usize = 3;
const DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970: i64 = 719_468;
const DAYS_IN_FOUR_HUNDRED_YEARS: i64 = 146_097;

#[derive(Clone, Copy)]
pub(crate) struct Day {
    year: i64,
    month: usize,
    day: u64,
    start_seconds: u64,
}

impl Day {
    pub(crate) fn of(seconds: u64) -> Self {
        let days = (seconds / SECONDS_IN_A_DAY) as i64;
        let shifted = days + DAYS_FROM_MARCH_OF_YEAR_ZERO_TO_1970;
        let era = shifted.div_euclid(DAYS_IN_FOUR_HUNDRED_YEARS);
        let day_of_era = shifted.rem_euclid(DAYS_IN_FOUR_HUNDRED_YEARS);
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u64;
        let month = if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year,
            month: month as usize,
            day,
            start_seconds: (seconds / SECONDS_IN_A_DAY) * SECONDS_IN_A_DAY,
        }
    }

    pub(crate) fn start_seconds(self) -> u64 {
        self.start_seconds
    }

    pub(crate) fn prefix(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub(crate) fn short(self) -> String {
        format!("{} {}", &self.month_name()[..SHORT_MONTH_LENGTH], self.day)
    }

    pub(crate) fn long(self) -> String {
        format!("{} {} {}", self.day, self.month_name(), self.year)
    }

    fn month_name(self) -> &'static str {
        MONTHS[self.month - 1]
    }
}
