use blossom_domain::text::hides_or_reorders;

pub const MAXIMUM_SETTING_LENGTH: usize = 256;

pub fn is_setting_value(value: &str) -> bool {
    value.chars().count() <= MAXIMUM_SETTING_LENGTH
        && value.chars().all(|character| {
            !character.is_control()
                && !hides_or_reorders(character)
                && !matches!(character, '\u{2028}' | '\u{2029}')
        })
}
