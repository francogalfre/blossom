const BLANK_LETTERS: [char; 4] = ['\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'];

pub fn line(text: &str, maximum_length: usize) -> Option<String> {
    let kept: String = text
        .chars()
        .map(|character| if is_kept(character) { character } else { ' ' })
        .collect();
    let line: String = kept
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(maximum_length)
        .collect();
    let line = line.trim_end();
    (!line.is_empty()).then(|| line.to_owned())
}

fn is_kept(character: char) -> bool {
    let is_letter_or_digit = character.is_alphanumeric() && !BLANK_LETTERS.contains(&character);
    is_letter_or_digit || character.is_ascii_punctuation()
}
