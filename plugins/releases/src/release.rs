use std::ops::{Range, RangeInclusive};

use blossom_plugin::{MAXIMUM_INDICATOR_LENGTH, MAXIMUM_TEXT_LENGTH, text};
use serde::Deserialize;

const DATE_LENGTH: usize = 10;
const TIME_SEPARATOR: char = 'T';
const DATE_SEPARATORS: [usize; 2] = [4, 7];
const MONTHS: RangeInclusive<u32> = 1..=12;
const DAYS: RangeInclusive<u32> = 1..=31;

#[derive(Deserialize)]
pub(crate) struct Release {
    tag_name: String,
    published_at: Option<String>,
}

impl Release {
    pub(crate) fn version(&self) -> Option<String> {
        let first_digit = self
            .tag_name
            .find(|character: char| character.is_ascii_digit())
            .unwrap_or_default();
        text::line(&self.tag_name[first_digit..], MAXIMUM_TEXT_LENGTH)
            .filter(|version| version.len() <= MAXIMUM_INDICATOR_LENGTH)
    }

    pub(crate) fn date(&self) -> Option<String> {
        let published = self.published_at.as_deref()?;
        let date = published.get(..DATE_LENGTH)?;
        let ends_well = published
            .get(DATE_LENGTH..)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(TIME_SEPARATOR));
        let has_its_shape =
            date.bytes()
                .enumerate()
                .all(|(index, byte)| match DATE_SEPARATORS.contains(&index) {
                    true => byte == b'-',
                    false => byte.is_ascii_digit(),
                });
        let number = |range: Range<usize>| date.get(range)?.parse::<u32>().ok();
        let is_a_day = number(5..7).is_some_and(|month| MONTHS.contains(&month))
            && number(8..10).is_some_and(|day| DAYS.contains(&day));
        (has_its_shape && is_a_day && ends_well).then(|| date.to_owned())
    }
}
