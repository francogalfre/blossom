mod kind;
mod part;

pub use kind::PartKind;
pub use part::DescriptionPart;

use crate::text::{hides_or_reorders, is_drawn};

const LONGEST_DESCRIPTION: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    parts: Vec<DescriptionPart>,
    is_cut: bool,
}

impl Description {
    pub fn read(text: &str) -> Self {
        let mut characters = text.chars();
        let mut parts: Vec<DescriptionPart> = Vec::new();
        for character in characters.by_ref().take(LONGEST_DESCRIPTION) {
            let kind = kind_of(character);
            let shown = match kind {
                PartKind::Escaped => character.escape_unicode().to_string(),
                PartKind::Plain | PartKind::Marked => character.to_string(),
            };
            match parts.last_mut() {
                Some(last) if last.kind == kind && kind != PartKind::Escaped => {
                    last.text.push_str(&shown);
                }
                _ => parts.push(DescriptionPart { text: shown, kind }),
            }
        }
        Self {
            parts,
            is_cut: characters.next().is_some(),
        }
    }

    pub fn parts(&self) -> &[DescriptionPart] {
        &self.parts
    }

    pub fn is_cut(&self) -> bool {
        self.is_cut
    }

    pub fn has_marks(&self) -> bool {
        self.parts.iter().any(|part| part.kind != PartKind::Plain)
    }

    pub fn text(&self) -> String {
        self.parts.iter().map(|part| part.text.as_str()).collect()
    }
}

fn kind_of(character: char) -> PartKind {
    let is_layout = matches!(character, '\n' | '\t' | ' ');
    let acts_or_hides = character.is_control()
        || hides_or_reorders(character)
        || !is_drawn(character)
        || character.is_whitespace();
    if acts_or_hides && !is_layout {
        PartKind::Escaped
    } else if !character.is_ascii() {
        PartKind::Marked
    } else {
        PartKind::Plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_command_is_one_plain_part_with_its_lines_and_tabs() {
        let description = Description::read("cd build\n\tbun run test");

        assert_eq!(
            description.parts(),
            [part("cd build\n\tbun run test", PartKind::Plain)]
        );
        assert!(!description.has_marks());
        assert!(!description.is_cut());
    }

    #[test]
    fn what_acts_hides_or_reorders_is_shown_as_its_code_one_character_at_a_time() {
        let description = Description::read("rm\u{a0}-rf\u{202e}\u{200b}\r~");

        assert_eq!(
            description.parts(),
            [
                part("rm", PartKind::Plain),
                part("\\u{a0}", PartKind::Escaped),
                part("-rf", PartKind::Plain),
                part("\\u{202e}", PartKind::Escaped),
                part("\\u{200b}", PartKind::Escaped),
                part("\\u{d}", PartKind::Escaped),
                part("~", PartKind::Plain),
            ]
        );
        assert!(description.has_marks());
    }

    #[test]
    fn a_literal_escape_stays_plain_and_is_told_from_a_real_one() {
        let literal = Description::read("echo \\u{202e}");
        let real = Description::read("echo \u{202e}");

        assert_eq!(literal.text(), real.text());
        assert_eq!(literal.parts(), [part("echo \\u{202e}", PartKind::Plain)]);
        assert_ne!(literal.parts(), real.parts());
    }

    #[test]
    fn every_character_outside_ascii_is_marked_as_it_is() {
        let description = Description::read("cat /etc/p\u{430}sswd \u{5d0}1 \u{2033}\u{338}é");

        assert_eq!(
            description.parts(),
            [
                part("cat /etc/p", PartKind::Plain),
                part("\u{430}", PartKind::Marked),
                part("sswd ", PartKind::Plain),
                part("\u{5d0}", PartKind::Marked),
                part("1 ", PartKind::Plain),
                part("\u{2033}\u{338}é", PartKind::Marked),
            ]
        );
        assert_eq!(
            description.text(),
            "cat /etc/p\u{430}sswd \u{5d0}1 \u{2033}\u{338}é"
        );
    }

    #[test]
    fn a_description_past_its_limit_is_cut_and_says_so() {
        let whole = Description::read(&"é".repeat(LONGEST_DESCRIPTION));
        let long = Description::read(&"é".repeat(LONGEST_DESCRIPTION + 1));

        assert!(!whole.is_cut());
        assert!(long.is_cut());
        assert_eq!(long.text().chars().count(), LONGEST_DESCRIPTION);
    }

    fn part(text: &str, kind: PartKind) -> DescriptionPart {
        DescriptionPart {
            text: text.to_owned(),
            kind,
        }
    }
}
