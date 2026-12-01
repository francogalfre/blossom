use std::iter::Peekable;
use std::str::Chars;

const LONGEST_TEXT: usize = 64 * 1024;
const ESCAPE: char = '\u{1B}';
const BELL: char = '\u{7}';
const TAB_WIDTH: usize = 4;

pub(super) fn printed(text: &str) -> (String, bool) {
    let (kept, is_cut) = last_part(text);
    let cleaned = without_what_a_terminal_reads(kept);
    let (kept, is_cut_again) = last_part(&cleaned);
    (kept.to_owned(), is_cut || is_cut_again)
}

fn last_part(text: &str) -> (&str, bool) {
    let mut start = text.len().saturating_sub(LONGEST_TEXT);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    (&text[start..], start > 0)
}

fn without_what_a_terminal_reads(text: &str) -> String {
    let mut printed = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            ESCAPE => skip_the_sequence(&mut characters),
            '\n' | '\r' => printed.push(character),
            '\t' => printed.extend(std::iter::repeat_n(' ', TAB_WIDTH)),
            '\u{2028}' | '\u{2029}' => printed.push('\n'),
            _ if character.is_control() => {}
            _ => printed.push(character),
        }
    }
    printed
}

fn skip_the_sequence(characters: &mut Peekable<Chars>) {
    match characters.next() {
        Some('[') => {
            characters.find(|character| ('@'..='~').contains(character));
        }
        Some(']' | 'P' | '_' | '^' | 'X') => skip_the_string(characters),
        Some(_) | None => {}
    }
}

fn skip_the_string(characters: &mut Peekable<Chars>) {
    while let Some(character) = characters.next() {
        if character == BELL || (character == ESCAPE && characters.next_if_eq(&'\\').is_some()) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colored_line_shows_no_codes() {
        assert_eq!(
            printed("\u{1B}[1;31merror\u{1B}[0m: the build broke\n"),
            ("error: the build broke\n".to_owned(), false)
        );
    }

    #[test]
    fn a_title_a_link_and_an_image_leave_nothing_but_their_text() {
        assert_eq!(
            printed(
                "\u{1B}]0;title\u{7}a \u{1B}]8;;https://example.com\u{1B}\\link\u{1B}]8;;\u{1B}\\ b\u{1B}_Gf=100;AAAA\u{1B}\\c\u{1B}Pq#0\u{1B}\\d"
            ),
            ("a link bcd".to_owned(), false)
        );
    }

    #[test]
    fn any_other_escape_goes_with_the_character_after_it() {
        assert_eq!(printed("a\u{1B}7b\u{1B}c"), ("ab".to_owned(), false));
    }

    #[test]
    fn a_sequence_the_text_leaves_unfinished_is_removed_to_its_end() {
        assert_eq!(printed("ok\u{1B}[38;5"), ("ok".to_owned(), false));
        assert_eq!(printed("ok\u{1B}]0;never ends"), ("ok".to_owned(), false));
        assert_eq!(printed("ok\u{1B}"), ("ok".to_owned(), false));
    }

    #[test]
    fn controls_go_tabs_widen_and_separators_break_the_line() {
        assert_eq!(
            printed("a\tb\u{7}\u{8}\u{7F}c\u{9B}31md\r\ne\u{2028}f\u{2029}"),
            ("a    bc31md\r\ne\nf\n".to_owned(), false)
        );
    }

    #[test]
    fn a_text_far_above_the_limit_keeps_its_last_part_at_a_character_boundary() {
        let text = format!("{}{}", "é".repeat(LONGEST_TEXT), "end");
        let (kept, is_cut) = printed(&text);

        assert!(is_cut);
        assert!(kept.len() <= LONGEST_TEXT);
        assert!(kept.ends_with("end"));
        assert!(kept.starts_with('é'));
    }

    #[test]
    fn tabs_that_widen_a_text_past_the_limit_cut_it() {
        let (kept, is_cut) = printed(&"\t".repeat(LONGEST_TEXT / 2));

        assert!(is_cut);
        assert_eq!(kept.len(), LONGEST_TEXT);
    }

    #[test]
    fn a_text_at_the_limit_is_whole() {
        let text = "a".repeat(LONGEST_TEXT);

        assert_eq!(printed(&text), (text.clone(), false));
    }
}
