use crate::text::{hides_or_reorders, is_drawn};

fn latin_lookalike(character: char) -> Option<char> {
    let latin = match character {
        'А' | 'а' | 'Α' | 'α' => 'a',
        'В' | 'в' | 'Β' | 'β' | 'Ь' | 'ь' => 'b',
        'С' | 'с' | 'Ϲ' | 'ϲ' => 'c',
        'ԁ' => 'd',
        'Е' | 'е' | 'Ё' | 'ё' | 'Ε' | 'ε' => 'e',
        'Н' | 'н' | 'Η' | 'һ' => 'h',
        'І' | 'і' | 'Ї' | 'ї' | 'Ι' | 'ι' | 'ӏ' | 'Ӏ' => 'i',
        'Ј' | 'ј' => 'j',
        'К' | 'к' | 'Κ' | 'κ' => 'k',
        'М' | 'м' | 'Μ' => 'm',
        'Ν' | 'η' | 'п' => 'n',
        'О' | 'о' | 'Ο' | 'ο' | 'σ' => 'o',
        'Р' | 'р' | 'Ρ' | 'ρ' => 'p',
        'ԛ' | 'Ԛ' => 'q',
        'Ѕ' | 'ѕ' => 's',
        'Т' | 'т' | 'Τ' | 'τ' => 't',
        'υ' | 'μ' => 'u',
        'ν' | 'Ѵ' | 'ѵ' => 'v',
        'Ԝ' | 'ԝ' | 'ω' => 'w',
        'Х' | 'х' | 'Χ' | 'χ' => 'x',
        'У' | 'у' | 'Υ' | 'γ' | 'Ү' | 'ү' => 'y',
        'Ζ' => 'z',
        'ᴀ' | 'Ꭺ' => 'a',
        'ʙ' | 'Ᏼ' => 'b',
        'ᴄ' | 'Ꮯ' => 'c',
        'ᴅ' => 'd',
        'ᴇ' | 'Ꭼ' => 'e',
        'ɢ' => 'g',
        'ʜ' | 'Ꮋ' => 'h',
        'ɪ' => 'i',
        'ᴊ' | 'Ꭻ' => 'j',
        'ᴋ' | 'Ꮶ' => 'k',
        'ʟ' | 'Ꮮ' => 'l',
        'ᴍ' | 'Ꮇ' => 'm',
        'ɴ' => 'n',
        'ᴏ' => 'o',
        'ᴘ' | 'Ꮲ' => 'p',
        'ʀ' => 'r',
        'ꜱ' | 'Ꮪ' => 's',
        'ᴛ' | 'Ꭲ' => 't',
        'ᴜ' => 'u',
        'ᴠ' => 'v',
        'ᴡ' | 'Ꮃ' => 'w',
        'ʏ' => 'y',
        'ᴢ' | 'Ꮓ' => 'z',
        '\u{1D400}'..='\u{1D6A3}' => mathematical_letter(character),
        '\u{1D7CE}'..='\u{1D7FF}' => mathematical_digit(character),
        '\u{FF21}'..='\u{FF3A}' => fullwidth(character, '\u{FF21}', 'a'),
        '\u{FF41}'..='\u{FF5A}' => fullwidth(character, '\u{FF41}', 'a'),
        '\u{FF10}'..='\u{FF19}' => fullwidth(character, '\u{FF10}', '0'),
        _ => return None,
    };
    Some(latin)
}

pub fn skeleton(text: &str) -> String {
    text.chars()
        .flat_map(|character| {
            latin_lookalike(character)
                .map_or_else(|| character.to_lowercase().collect(), |latin| vec![latin])
        })
        .filter(|character| {
            character.is_alphanumeric() && is_drawn(*character) && !hides_or_reorders(*character)
        })
        .map(|character| match character {
            '0' => 'o',
            '1' | 'i' => 'l',
            other => other,
        })
        .collect()
}

fn mathematical_letter(character: char) -> char {
    let place = (u32::from(character) - 0x1D400) % 52 % 26;
    char::from_u32(u32::from('a') + place).unwrap_or(character)
}

fn mathematical_digit(character: char) -> char {
    let place = (u32::from(character) - 0x1D7CE) % 10;
    char::from_u32(u32::from('0') + place).unwrap_or(character)
}

fn fullwidth(character: char, first: char, ascii_first: char) -> char {
    let offset = u32::from(character) - u32::from(first);
    char::from_u32(u32::from(ascii_first) + offset).unwrap_or(character)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_of_another_script_that_draws_like_a_latin_one_reads_as_it() {
        assert_eq!(latin_lookalike('о'), Some('o'));
        assert_eq!(latin_lookalike('Ρ'), Some('p'));
        assert_eq!(latin_lookalike('ｒ'), Some('r'));
        assert_eq!(latin_lookalike('o'), None);
        assert_eq!(latin_lookalike('ж'), None);
    }

    #[test]
    fn names_that_differ_in_case_spacing_punctuation_or_lookalikes_share_a_skeleton() {
        for name in [
            "claude code",
            "Claude-Code",
            "СLAUDE CODE",
            "Сlaude\u{200B} Cоde",
            "C1aude Code",
        ] {
            assert_eq!(skeleton(name), skeleton("Claude Code"), "{name:?}");
        }
        assert_ne!(skeleton("Codex"), skeleton("Claude Code"));
        assert_eq!(skeleton("ｃｏｄｅｘ"), skeleton("Codex"));
        for disguised in [
            "Codex\u{3164}",
            "\u{1D5A2}\u{1D5C8}\u{1D5BD}\u{1D5BE}\u{1D5D1}",
            "\u{1D04}odex",
            "\u{13DF}odex",
        ] {
            assert_eq!(skeleton(disguised), skeleton("Codex"), "{disguised:?}");
        }
    }
}
