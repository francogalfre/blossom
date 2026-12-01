use blossom_plugin::{MAXIMUM_TEXT_LENGTH, text};

const WORDS: [&str; 2] = ["TODO", "FIXME"];

pub(crate) struct Mark {
    pub(crate) path: String,
    pub(crate) line: usize,
    pub(crate) text: Option<String>,
}

impl Mark {
    pub(crate) fn found(path: &str, index: usize, line: &str) -> Self {
        Self {
            path: path.to_owned(),
            line: index + 1,
            text: text::line(line, MAXIMUM_TEXT_LENGTH),
        }
    }
}

pub(crate) fn is_marked(line: &str) -> bool {
    WORDS.iter().any(|word| {
        line.match_indices(word).any(|(start, _)| {
            let before = line[..start].chars().next_back();
            let after = line[start + word.len()..].chars().next();
            !before.is_some_and(is_part_of_a_word) && !after.is_some_and(is_part_of_a_word)
        })
    })
}

fn is_part_of_a_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
