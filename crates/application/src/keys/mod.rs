mod keystroke;

pub use keystroke::Keystroke;

use blossom_domain::request::{MOST_OPTIONS, PermissionOptionKind, PermissionRequest};

const LAST_DIGIT: char = char::from_digit(MOST_OPTIONS as u32 + 1, 10).unwrap();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerKey {
    pub character: char,
    pub holds_shift: bool,
}

impl AnswerKey {
    pub fn pressed(keystroke: &Keystroke) -> Option<Self> {
        if keystroke.holds_another_modifier {
            return None;
        }
        let letter = |text: &str| {
            let mut characters = text.chars();
            let character = characters.next()?.to_ascii_lowercase();
            let is_one_letter = character.is_ascii_lowercase() && characters.next().is_none();
            is_one_letter.then_some(Self {
                character,
                holds_shift: keystroke.holds_shift,
            })
        };
        let digit = ('1'..=LAST_DIGIT)
            .zip(1..)
            .find_map(|(character, position)| {
                let is_typed = keystroke.typed == character.to_string();
                let is_in_place = keystroke.digit_position == Some(position);
                (is_typed || is_in_place).then_some(Self {
                    character,
                    holds_shift: false,
                })
            });
        letter(&keystroke.typed)
            .or(digit)
            .or_else(|| keystroke.latin.as_deref().and_then(letter))
    }

    pub fn of_permission(permission: &PermissionRequest) -> Vec<Option<Self>> {
        permission
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| {
                let is_first_of_its_kind = permission
                    .options
                    .iter()
                    .position(|earlier| earlier.kind == option.kind)
                    == Some(index);
                (is_first_of_its_kind && permission.can_be_chosen(option))
                    .then(|| Self::of_kind(option.kind))
            })
            .collect()
    }

    pub fn of_question_option(index: usize) -> Option<Self> {
        let character = char::from_digit(u32::try_from(index + 1).ok()?, 10)?;
        ('1'..=LAST_DIGIT).contains(&character).then_some(Self {
            character,
            holds_shift: false,
        })
    }

    fn of_kind(kind: PermissionOptionKind) -> Self {
        let (character, holds_shift) = match kind {
            PermissionOptionKind::AllowOnce => ('a', false),
            PermissionOptionKind::AllowAlways => ('a', true),
            PermissionOptionKind::RejectOnce => ('d', false),
            PermissionOptionKind::RejectAlways => ('d', true),
        };
        Self {
            character,
            holds_shift,
        }
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::request::{Description, OptionIdentifier, PermissionOption};

    use super::*;

    #[test]
    fn a_letter_is_the_one_its_key_types_on_a_latin_layout() {
        let french_key_printed_a = typed("a", Some("a"));
        let dvorak_d = typed("d", None);
        let french_q_where_united_states_has_a = typed("q", Some("q"));

        assert_eq!(
            AnswerKey::pressed(&french_key_printed_a),
            Some(key('a', false))
        );
        assert_eq!(AnswerKey::pressed(&dvorak_d), Some(key('d', false)));
        assert_eq!(
            AnswerKey::pressed(&french_q_where_united_states_has_a),
            Some(key('q', false))
        );
    }

    #[test]
    fn shift_makes_the_always_key_and_caps_lock_does_not() {
        let shifted = Keystroke {
            holds_shift: true,
            ..typed("A", None)
        };
        let caps_lock = typed("A", None);

        assert_eq!(AnswerKey::pressed(&shifted), Some(key('a', true)));
        assert_eq!(AnswerKey::pressed(&caps_lock), Some(key('a', false)));
    }

    #[test]
    fn on_a_layout_without_latin_letters_a_key_is_the_letter_of_the_latin_layout() {
        let russian_key_of_a = typed("ф", Some("a"));
        let greek_key_of_d = Keystroke {
            holds_shift: true,
            ..typed("Δ", Some("d"))
        };

        assert_eq!(AnswerKey::pressed(&russian_key_of_a), Some(key('a', false)));
        assert_eq!(AnswerKey::pressed(&greek_key_of_d), Some(key('d', true)));
        assert_eq!(AnswerKey::pressed(&typed("ф", None)), None);
    }

    #[test]
    fn a_digit_is_the_one_typed_or_the_place_of_its_key_with_or_without_shift() {
        let united_states_one = in_place("1", 1);
        let french_one_without_shift = in_place("&", 1);
        let french_two_with_shift = Keystroke {
            holds_shift: true,
            ..in_place("2", 2)
        };
        let keypad_three = in_place("3", 3);
        let dvorak_programmer_four = in_place("{", 4);

        assert_eq!(
            AnswerKey::pressed(&united_states_one),
            Some(key('1', false))
        );
        assert_eq!(
            AnswerKey::pressed(&french_one_without_shift),
            Some(key('1', false))
        );
        assert_eq!(
            AnswerKey::pressed(&french_two_with_shift),
            Some(key('2', false))
        );
        assert_eq!(AnswerKey::pressed(&keypad_three), Some(key('3', false)));
        assert_eq!(
            AnswerKey::pressed(&dvorak_programmer_four),
            Some(key('4', false))
        );
        assert_eq!(AnswerKey::pressed(&in_place("5", 5)), Some(key('5', false)));
        assert_eq!(AnswerKey::pressed(&in_place("6", 6)), None);
    }

    #[test]
    fn a_key_held_with_command_control_or_option_answers_nothing() {
        for keystroke in [typed("a", None), in_place("1", 1)] {
            let held = Keystroke {
                holds_another_modifier: true,
                ..keystroke
            };
            assert_eq!(AnswerKey::pressed(&held), None);
        }
    }

    #[test]
    fn the_first_option_of_each_kind_that_can_be_chosen_has_the_key_of_its_kind() {
        let options = vec![
            option("allow", PermissionOptionKind::AllowOnce),
            option("again", PermissionOptionKind::AllowOnce),
            option("always", PermissionOptionKind::AllowAlways),
            option("reject", PermissionOptionKind::RejectOnce),
            option("never", PermissionOptionKind::RejectAlways),
        ];
        let whole = PermissionRequest {
            description: Description::read("rm -rf build"),
            options: options.clone(),
            content: None,
        };
        let cut = PermissionRequest {
            description: Description::read(&"x".repeat(8193)),
            options,
            content: None,
        };

        assert_eq!(
            AnswerKey::of_permission(&whole),
            [
                Some(key('a', false)),
                None,
                Some(key('a', true)),
                Some(key('d', false)),
                Some(key('d', true))
            ]
        );
        assert_eq!(
            AnswerKey::of_permission(&cut),
            [
                None,
                None,
                None,
                Some(key('d', false)),
                Some(key('d', true))
            ]
        );
    }

    #[test]
    fn the_options_of_a_question_and_its_field_have_the_keys_one_to_five() {
        let keys: Vec<_> = (0..6).map(AnswerKey::of_question_option).collect();

        assert_eq!(
            keys,
            [
                Some(key('1', false)),
                Some(key('2', false)),
                Some(key('3', false)),
                Some(key('4', false)),
                Some(key('5', false)),
                None
            ]
        );
    }

    fn typed(typed: &str, latin: Option<&str>) -> Keystroke {
        Keystroke {
            typed: typed.to_owned(),
            latin: latin.map(str::to_owned),
            digit_position: None,
            holds_shift: false,
            holds_another_modifier: false,
        }
    }

    fn in_place(typed_character: &str, position: u8) -> Keystroke {
        Keystroke {
            digit_position: Some(position),
            ..typed(typed_character, None)
        }
    }

    fn key(character: char, holds_shift: bool) -> AnswerKey {
        AnswerKey {
            character,
            holds_shift,
        }
    }

    fn option(identifier: &str, kind: PermissionOptionKind) -> PermissionOption {
        PermissionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: identifier.to_owned(),
            kind,
            takes_note: false,
        }
    }
}
