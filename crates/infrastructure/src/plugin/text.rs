use icu_properties::CodePointMapData;
use icu_properties::props::{GeneralCategory, GeneralCategoryGroup};

pub(crate) const MAXIMUM_DETAIL_LENGTH: usize = 256;
const MAXIMUM_STACKED_MARKS: usize = 4;
const MAXIMUM_JOINERS_IN_A_ROW: usize = 2;
const MAXIMUM_COMMAND_IDENTIFIER_LENGTH: usize = 64;
const MAXIMUM_FOLDER_NAME_LENGTH: usize = 32;
const MAXIMUM_HOST_NAME_LENGTH: usize = 253;
const JOINERS: [char; 3] = ['\u{200c}', '\u{200d}', '\u{fe0f}'];
const BLANK_RANGES: [(char, char); 10] = [
    ('\u{034f}', '\u{034f}'),
    ('\u{115f}', '\u{1160}'),
    ('\u{17b4}', '\u{17b5}'),
    ('\u{180b}', '\u{180f}'),
    ('\u{2800}', '\u{2800}'),
    ('\u{3164}', '\u{3164}'),
    ('\u{fe00}', '\u{fe0e}'),
    ('\u{ffa0}', '\u{ffa0}'),
    ('\u{fffc}', '\u{fffc}'),
    ('\u{e0100}', '\u{e01ef}'),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Hidden,
    Joiner,
    Space,
    Mark,
    Visible,
}

pub(crate) fn is_plain_line(text: &str, maximum_length: usize) -> bool {
    let mut has_something_to_read = false;
    let mut follows_a_visible_character = false;
    let mut stacked_marks = 0;
    let mut joiners_in_a_row = 0;
    for character in text.chars() {
        let kind = kind(character);
        joiners_in_a_row = match kind {
            Kind::Joiner => joiners_in_a_row + 1,
            _ => 0,
        };
        match kind {
            Kind::Hidden => return false,
            Kind::Joiner => {
                if !follows_a_visible_character || joiners_in_a_row > MAXIMUM_JOINERS_IN_A_ROW {
                    return false;
                }
            }
            Kind::Space => {
                follows_a_visible_character = false;
                stacked_marks = 0;
            }
            Kind::Mark => {
                stacked_marks += 1;
                if !follows_a_visible_character || stacked_marks > MAXIMUM_STACKED_MARKS {
                    return false;
                }
            }
            Kind::Visible => {
                has_something_to_read = true;
                follows_a_visible_character = true;
                stacked_marks = 0;
            }
        }
    }
    has_something_to_read && text.chars().count() <= maximum_length
}

pub(super) fn is_plain_text(text: &str, maximum_length: usize) -> bool {
    let mut lines = text
        .split(['\n', '\t'])
        .filter(|line| !line.trim().is_empty());
    let has_something_to_read = lines.clone().next().is_some();
    has_something_to_read
        && lines.all(|line| is_plain_line(line, maximum_length))
        && text.chars().count() <= maximum_length
}

pub(crate) fn is_command_identifier(text: &str) -> bool {
    let is_a_letter_or_digit = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let starts_with_one = text.bytes().next().is_some_and(is_a_letter_or_digit);
    let has_only_its_characters = text
        .bytes()
        .all(|byte| is_a_letter_or_digit(byte) || matches!(byte, b'.' | b'_' | b'-'));
    starts_with_one && has_only_its_characters && text.len() <= MAXIMUM_COMMAND_IDENTIFIER_LENGTH
}

pub(crate) fn is_folder_name(text: &str) -> bool {
    text.bytes()
        .next()
        .is_some_and(|byte| byte.is_ascii_lowercase())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && text.len() <= MAXIMUM_FOLDER_NAME_LENGTH
}

pub(crate) fn is_host_name(text: &str) -> bool {
    let has_only_labels = text.split('.').all(|label| {
        let has_its_characters = label
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        !label.is_empty() && has_its_characters && !label.starts_with('-') && !label.ends_with('-')
    });
    has_only_labels && text.len() <= MAXIMUM_HOST_NAME_LENGTH
}

pub(crate) fn flattened(text: &str, maximum_length: usize) -> String {
    let visible: String = text
        .chars()
        .map(|character| match kind(character) {
            Kind::Visible => character,
            _ => ' ',
        })
        .collect();
    let line = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(maximum_length).collect()
}

fn kind(character: char) -> Kind {
    let category = CodePointMapData::<GeneralCategory>::new().get(character);
    let is_blank = BLANK_RANGES
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&character));
    if JOINERS.contains(&character) {
        Kind::Joiner
    } else if is_blank || is_hidden(category) {
        Kind::Hidden
    } else if category == GeneralCategory::SpaceSeparator {
        Kind::Space
    } else if GeneralCategoryGroup::Mark.contains(category) {
        Kind::Mark
    } else {
        Kind::Visible
    }
}

fn is_hidden(category: GeneralCategory) -> bool {
    GeneralCategoryGroup::Other.contains(category)
        || category == GeneralCategory::LineSeparator
        || category == GeneralCategory::ParagraphSeparator
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_line_of_text_is_plain() {
        for text in [
            "Tally",
            "3 of 4",
            "Añadir uno",
            "Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t",
            "日本語",
            "می\u{200c}خواهم",
            "👩\u{200d}💻 at work",
            "I ❤\u{fe0f}\u{200d}🔥 it",
            "สวัสดี",
            "שָׁלוֹם",
            "नमस्ते",
            "a\u{3000}b",
        ] {
            assert!(is_plain_line(text, 16), "{text:?}");
        }
    }

    #[test]
    fn text_with_nothing_to_read_is_not_a_line() {
        for text in [
            "",
            " ",
            "\u{a0}",
            "\u{200b}",
            "\u{2060}",
            "\u{feff}",
            "\u{ad}",
            "\u{3164}",
            "\u{2800}",
            "\u{180e}",
            "\u{34f}",
            "\u{200d}",
            "\u{fe0f}",
            " \u{200d} ",
            "\u{0301}",
        ] {
            assert!(!is_plain_line(text, 16), "{text:?}");
        }
    }

    #[test]
    fn text_past_the_longest_allowed_is_not_a_line() {
        assert!(is_plain_line(&"é".repeat(16), 16));
        assert!(!is_plain_line(&"é".repeat(17), 16));
    }

    #[test]
    fn text_that_breaks_or_reorders_the_line_is_not_plain() {
        for text in [
            "two\nlines",
            "a\ttab",
            "bell\u{7}",
            "escape\u{1b}[31m",
            "exe.\u{202e}fdp",
            "isolate\u{2066}d",
            "mark\u{200f}",
            "separator\u{2028}",
            "paragraph\u{2029}",
        ] {
            assert!(!is_plain_line(text, 64), "{text:?}");
        }
    }

    #[test]
    fn text_that_hides_something_is_not_plain() {
        for text in [
            "Tally\u{e0049}\u{e0067}\u{e006e}",
            "Tally\u{206a}",
            "Tally\u{fff9}note\u{fffb}",
            "Tally\u{fffc}",
            "Tally\u{e000}",
            "Tally\u{f0000}",
            "Ta\u{200b}lly",
            "Ta\u{ad}lly",
            "Tally \u{200d}",
            "T\u{200d}\u{200d}\u{200d}ally",
            "Tally\u{fe00}",
            "Tally\u{e0100}",
            "Tally\u{fdd0}",
            "Tally\u{ffff}",
            "Tally\u{0378}",
            "Tally\u{2064}",
        ] {
            assert!(!is_plain_line(text, 64), "{text:?}");
        }
    }

    #[test]
    fn marks_stacked_past_what_a_language_writes_are_not_plain() {
        let stacked = |count: usize| format!("Z{}", "\u{0301}".repeat(count));

        assert!(is_plain_line(&stacked(MAXIMUM_STACKED_MARKS), 64));
        assert!(!is_plain_line(&stacked(MAXIMUM_STACKED_MARKS + 1), 64));
        assert!(!is_plain_line(&"\u{20dd}".repeat(2), 64));
        for mark in ['\u{0e49}', '\u{0489}', '\u{05b4}', '\u{0903}'] {
            let stacked = format!("Z{}", mark.to_string().repeat(MAXIMUM_STACKED_MARKS + 1));
            assert!(!is_plain_line(&stacked, 64), "{mark:?}");
        }
    }

    #[test]
    fn text_of_several_lines_is_plain_when_each_line_is() {
        for text in ["|||| ||", "first\n\tsecond\n\n  third\n", "\n\ncount: 3"] {
            assert!(is_plain_text(text, 64), "{text:?}");
        }
        for text in [
            "",
            "\n\t \n",
            "first\r\nsecond",
            "first\nse\u{200b}cond",
            "first\n\u{202e}second",
            "bell\u{7}",
        ] {
            assert!(!is_plain_text(text, 64), "{text:?}");
        }
        assert!(is_plain_text(&"line\n".repeat(12), 60));
        assert!(!is_plain_text(&"line\n".repeat(13), 60));
    }

    #[test]
    fn a_command_identifier_is_lowercase_and_has_no_space() {
        for identifier in ["add", "reset-all", "tally.add_one", "2x", &"a".repeat(64)] {
            assert!(is_command_identifier(identifier), "{identifier:?}");
        }
        for identifier in [
            "",
            "Add",
            "add one",
            "-add",
            ".add",
            "añadir",
            "add\n",
            &"a".repeat(65),
        ] {
            assert!(!is_command_identifier(identifier), "{identifier:?}");
        }
    }

    #[test]
    fn a_host_name_is_lowercase_labels_and_nothing_else() {
        for host in [
            "example.com",
            "api.example.com",
            "localhost",
            "127.0.0.1",
            "a-b.io",
        ] {
            assert!(is_host_name(host), "{host:?}");
        }
        for host in [
            "",
            "Example.com",
            "*.example.com",
            "example.com:8080",
            "https://example.com",
            "user@example.com",
            "example.com/path",
            "example..com",
            ".example.com",
            "-example.com",
            "[::1]",
            "exa mple.com",
            &"a".repeat(254),
        ] {
            assert!(!is_host_name(host), "{host:?}");
        }
    }

    #[test]
    fn flattened_text_is_one_plain_line_within_its_length() {
        assert_eq!(
            flattened(
                "error:\n  0: \u{1b}[31mtrap\u{202e}\u{200b} at  describe\t",
                64
            ),
            "error: 0: [31mtrap at describe"
        );
        assert_eq!(flattened("too long to keep", 8), "too long");
        assert_eq!(flattened("\n\u{200b}", 8), "");
        assert!(is_plain_line(&flattened("a\u{0301}\nb", 8), 8));
    }
}
