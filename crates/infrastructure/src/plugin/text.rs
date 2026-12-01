const REORDERING_CHARACTERS: [char; 12] = [
    '\u{061c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}',
    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
];
const LINE_SEPARATORS: [char; 2] = ['\u{2028}', '\u{2029}'];

pub(super) fn is_plain_line(text: &str, maximum_length: usize) -> bool {
    let has_something_to_read = !text.trim().is_empty();
    let is_short_enough = text.chars().count() <= maximum_length;
    let is_plain = text.chars().all(|character| {
        !character.is_control()
            && !REORDERING_CHARACTERS.contains(&character)
            && !LINE_SEPARATORS.contains(&character)
    });
    has_something_to_read && is_short_enough && is_plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_line_of_text_is_plain() {
        for text in ["Tally", "3 of 4", "Añadir uno", "日本語", "👩‍💻 at work"] {
            assert!(is_plain_line(text, 16), "{text:?}");
        }
    }

    #[test]
    fn text_with_nothing_to_read_is_not_a_line() {
        for text in ["", " ", "\u{a0}"] {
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
}
