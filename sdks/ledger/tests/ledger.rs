use blossom_ledger::{Date, seconds};

const NOON_OF_THE_FIRST_OF_DECEMBER: u64 = 1_796_126_400;

#[test]
fn a_date_and_its_days_since_1970_are_the_same_both_ways() {
    for days in [-719_468, -1, 0, 59, 20_423, 20_788, 2_932_896] {
        assert_eq!(Date::of(days).days(), days);
    }
    assert_eq!(
        Date::of(20_788),
        Date {
            year: 2026,
            month: 12,
            day: 1
        }
    );
    assert_eq!(
        seconds("2026-12-01T12:00:00.000Z"),
        Some(NOON_OF_THE_FIRST_OF_DECEMBER as i64)
    );
    assert_eq!(seconds("2026-13-01T12:00:00"), None);
    assert_eq!(seconds("2026-12-01 12:00:00"), None);
}
