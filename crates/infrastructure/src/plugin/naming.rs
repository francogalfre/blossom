use blossom_application::plugin::PluginIdentifier;

const MAXIMUM_IDENTIFIER_LENGTH: usize = 64;
const SEPARATOR: char = '-';
const FALLBACK: &str = "plugin";

pub(super) fn is_identifier(name: &str) -> bool {
    let has_only_words = name.split(SEPARATOR).all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    has_only_words && name.len() <= MAXIMUM_IDENTIFIER_LENGTH
}

pub(super) fn identifier_for(file_stem: &str) -> PluginIdentifier {
    let words: Vec<String> = file_stem
        .to_ascii_lowercase()
        .split(|character: char| !character.is_ascii_lowercase() && !character.is_ascii_digit())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect();
    let mut name = words.join(&SEPARATOR.to_string());
    name.truncate(MAXIMUM_IDENTIFIER_LENGTH);
    let name = name.trim_end_matches(SEPARATOR);
    PluginIdentifier(if name.is_empty() { FALLBACK } else { name }.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercase_words_joined_by_hyphens_are_an_identifier() {
        for name in ["tally", "weather-2", "a", &"a".repeat(64)] {
            assert!(is_identifier(name), "{name:?}");
        }
    }

    #[test]
    fn a_name_that_could_leave_the_folder_is_not_an_identifier() {
        for name in [
            "",
            ".",
            "..",
            "../tally",
            "tally/../../configuration",
            "/etc/passwd",
            "tally.wasm",
            "Tally",
            "tally ",
            "-tally",
            "tally-",
            "ta--lly",
            "tally\0",
            "tälly",
            &"a".repeat(65),
        ] {
            assert!(!is_identifier(name), "{name:?}");
        }
    }

    #[test]
    fn the_name_of_a_file_becomes_an_identifier() {
        for (file_stem, identifier) in [
            ("tally", "tally"),
            ("Weather Plugin", "weather-plugin"),
            ("blossom_tally.v2", "blossom-tally-v2"),
            ("..", "plugin"),
            ("🙂", "plugin"),
            ("../../etc/passwd", "etc-passwd"),
        ] {
            assert_eq!(identifier_for(file_stem).0, identifier);
            assert!(is_identifier(&identifier_for(file_stem).0));
        }
        assert!(is_identifier(&identifier_for(&"ab-".repeat(40)).0));
    }
}
