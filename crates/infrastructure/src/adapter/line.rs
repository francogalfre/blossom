const LONGEST_LINE: usize = 240;

pub(super) fn one_line(text: &str) -> Option<String> {
    let line: String = text
        .chars()
        .filter(|character| !is_invisible(*character))
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(LONGEST_LINE)
        .collect();
    (!line.is_empty()).then_some(line)
}

fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_loses_what_cannot_be_seen_and_what_would_break_it() {
        assert_eq!(
            one_line("\n Running\tthe\u{7} tests \r\n"),
            Some("Running the  tests".to_owned())
        );
        assert_eq!(
            one_line("left\u{202E}right\u{200B}"),
            Some("leftright".to_owned())
        );
    }

    #[test]
    fn a_line_of_nothing_visible_is_no_line() {
        assert_eq!(one_line(""), None);
        assert_eq!(one_line(" \n\t"), None);
        assert_eq!(one_line("\u{200B}\u{7}\u{202E}"), None);
    }

    #[test]
    fn a_line_is_cut_at_its_longest() {
        let long = "é".repeat(LONGEST_LINE + 1);

        assert_eq!(
            one_line(&long).map(|line| line.chars().count()),
            Some(LONGEST_LINE)
        );
    }
}
