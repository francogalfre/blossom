const LONGEST_LINE: usize = 240;
const CUT_MARK: char = '…';

pub(super) fn one_line(text: &str) -> Option<String> {
    let words = text
        .split(|character: char| character.is_whitespace() || character.is_control())
        .map(|word| {
            word.chars()
                .filter(|character| !hides_or_reorders(*character))
        })
        .filter(|word| word.clone().next().is_some());
    let mut characters = words
        .enumerate()
        .flat_map(|(position, word)| (position > 0).then_some(' ').into_iter().chain(word))
        .skip_while(|character| !is_drawn(*character));
    let mut line: String = characters.by_ref().take(LONGEST_LINE).collect();
    let is_cut = characters.next().is_some();
    if is_cut {
        line.pop();
        while line.ends_with(|character: char| !is_drawn(character)) {
            line.pop();
        }
    }
    if !line.chars().any(is_drawn) {
        return None;
    }
    if is_cut {
        line.push(CUT_MARK);
    }
    Some(line)
}

pub(super) fn with_what_hides_shown(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for character in text.chars() {
        if hides_or_reorders(character) {
            shown.extend(character.escape_unicode());
        } else {
            shown.push(character);
        }
    }
    shown
}

fn hides_or_reorders(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'
            | '\u{200E}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF0}'..='\u{FFF8}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn is_drawn(character: char) -> bool {
    !matches!(
        character,
        ' ' | '\u{034F}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FFA0}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0080}'..='\u{E00FF}'
            | '\u{E0100}'..='\u{E01EF}'
            | '\u{E01F0}'..='\u{E0FFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_single_spaces_where_the_text_had_breaks_tabs_and_controls() {
        assert_eq!(
            one_line("\n Running\tthe\u{7} tests \r\n"),
            Some("Running the tests".to_owned())
        );
        assert_eq!(
            one_line("Deploying\u{2028}to\u{2029}production"),
            Some("Deploying to production".to_owned())
        );
    }

    #[test]
    fn a_line_loses_what_hides_or_reorders_it_and_keeps_what_joins_it() {
        assert_eq!(
            one_line("left\u{202E}right\u{200B}\u{061C}\u{E0041}\u{206A}"),
            Some("leftright".to_owned())
        );
        assert_eq!(
            one_line("👩\u{200D}💻 می\u{200C}خواهم"),
            Some("👩\u{200D}💻 می\u{200C}خواهم".to_owned())
        );
    }

    #[test]
    fn a_line_with_nothing_to_draw_is_no_line() {
        for nothing in [
            "",
            " \n\t",
            "\u{200B}\u{7}\u{202E}",
            "\u{3164}",
            "\u{2800}\u{FE0F}",
            "\u{200D} \u{034F}",
            "\u{E0041}\u{180E}",
        ] {
            assert_eq!(one_line(nothing), None, "{nothing:?}");
        }
    }

    #[test]
    fn a_line_is_trimmed_before_it_is_cut_and_says_that_it_was_cut() {
        let padded = format!("{}x", " ".repeat(LONGEST_LINE + 60));
        assert_eq!(one_line(&padded), Some("x".to_owned()));

        let whole = "é".repeat(LONGEST_LINE);
        assert_eq!(one_line(&whole), Some(whole.clone()));

        let long = "é".repeat(LONGEST_LINE + 1);
        let cut = one_line(&long).unwrap_or_default();
        assert_eq!(cut.chars().count(), LONGEST_LINE);
        assert!(cut.ends_with(CUT_MARK));
    }

    #[test]
    fn what_draws_nothing_at_the_start_of_a_line_goes_before_it_is_cut() {
        let padded = format!("{}Deploy", "\u{3164}\u{200D}".repeat(LONGEST_LINE));
        assert_eq!(one_line(&padded), Some("Deploy".to_owned()));
        assert_eq!(
            one_line("\u{FE0F} \u{2800} ready"),
            Some("ready".to_owned())
        );
    }

    #[test]
    fn a_cut_line_with_nothing_to_draw_is_no_line() {
        for nothing in ["\u{200D}", "\u{3164}", "\u{FE0F}"] {
            let long = nothing.repeat(LONGEST_LINE + 1);
            assert_eq!(one_line(&long), None, "{nothing:?}");
        }
    }

    #[test]
    fn a_cut_never_ends_in_a_space_or_a_joiner_before_its_mark() {
        let spaced = format!("{} bc", "a".repeat(LONGEST_LINE - 2));
        assert_eq!(
            one_line(&spaced),
            Some(format!("{}{CUT_MARK}", "a".repeat(LONGEST_LINE - 2)))
        );

        let joined = format!("{}\u{200D}bc", "a".repeat(LONGEST_LINE - 2));
        assert_eq!(
            one_line(&joined),
            Some(format!("{}{CUT_MARK}", "a".repeat(LONGEST_LINE - 2)))
        );
    }

    #[test]
    fn what_hides_or_reorders_a_text_is_shown_as_its_escape() {
        assert_eq!(
            with_what_hides_shown("echo ok\u{202E}\nfi"),
            "echo ok\\u{202e}\nfi"
        );
    }
}
