use crate::text::{hides_or_reorders, is_blank, is_drawn};

pub const MOST_OPTIONS: usize = 4;
const LONGEST_OPTION_IDENTIFIER: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionIdentifier(pub String);

pub(crate) fn can_be_offered(options: &[(&OptionIdentifier, &str)]) -> bool {
    if !(1..=MOST_OPTIONS).contains(&options.len()) {
        return false;
    }
    let is_each_fit = options.iter().all(|(identifier, name)| {
        let identifier_length = identifier.0.chars().count();
        (1..=LONGEST_OPTION_IDENTIFIER).contains(&identifier_length) && !is_blank(name)
    });
    let is_each_distinct = options
        .iter()
        .enumerate()
        .all(|(position, (identifier, name))| {
            options[..position]
                .iter()
                .all(|(earlier_identifier, earlier_name)| {
                    earlier_identifier != identifier && !drawn(earlier_name).eq(drawn(name))
                })
        });
    is_each_fit && is_each_distinct
}

fn drawn(name: &str) -> impl Iterator<Item = char> + '_ {
    name.chars().filter(|character| {
        is_drawn(*character)
            && !hides_or_reorders(*character)
            && !character.is_whitespace()
            && !character.is_control()
    })
}
