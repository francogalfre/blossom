use super::limits::{MOST_NAME_CHARACTERS, MOST_NAME_WORDS};

const BRANCH_PREFIX: &str = "blossom/";
const UNNAMED: &str = "session";
const JOINER: char = '-';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeName(String);

impl WorktreeName {
    pub fn of(text: &str) -> Option<Self> {
        let line = text
            .lines()
            .find(|line| line.chars().any(char::is_alphanumeric))?;
        let mut words: Vec<String> = Vec::new();
        let mut word = String::new();
        for character in line.chars().flat_map(char::to_lowercase).map(plain) {
            if character.is_ascii_alphanumeric() {
                word.push(character);
            } else if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        }
        if !word.is_empty() {
            words.push(word);
        }
        let mut name = String::new();
        for word in words.iter().take(MOST_NAME_WORDS) {
            let joined = name.len() + usize::from(!name.is_empty()) + word.len();
            if joined > MOST_NAME_CHARACTERS {
                if name.is_empty() {
                    word[..MOST_NAME_CHARACTERS].clone_into(&mut name);
                }
                break;
            }
            if !name.is_empty() {
                name.push(JOINER);
            }
            name.push_str(word);
        }
        (!name.is_empty()).then_some(Self(name))
    }

    pub fn proposed(prompt: &str) -> Self {
        Self::of(prompt).unwrap_or_else(|| Self(UNNAMED.to_owned()))
    }

    pub fn of_branch(branch: &str) -> Option<Self> {
        let name = branch.strip_prefix(BRANCH_PREFIX)?;
        Self::of(name).filter(|made| made.0 == name)
    }

    pub fn numbered(&self, number: u32) -> Self {
        let suffix = format!("{JOINER}{number}");
        let room = MOST_NAME_CHARACTERS - suffix.len();
        let base = self.0[..self.0.len().min(room)].trim_end_matches(JOINER);
        Self(format!("{base}{suffix}"))
    }

    pub fn text(&self) -> &str {
        &self.0
    }

    pub fn branch(&self) -> String {
        format!("{BRANCH_PREFIX}{}", self.0)
    }
}

fn plain(character: char) -> char {
    match character {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        'ý' | 'ÿ' => 'y',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(text: &str) -> Option<String> {
        WorktreeName::of(text).map(|name| name.0)
    }

    #[test]
    fn a_name_is_the_first_words_of_the_first_line_in_lowercase_joined_by_hyphens() {
        assert_eq!(
            named("Fix the flaky notch tests and open a pull request").as_deref(),
            Some("fix-the-flaky-notch-tests")
        );
        assert_eq!(
            named("```\nArreglá la sesión, ¡ya!").as_deref(),
            Some("arregla-la-sesion-ya")
        );
        assert_eq!(named("Ship v2.1 now").as_deref(), Some("ship-v2-1-now"));
        assert_eq!(named("日本語のテスト"), None);
        assert_eq!(named("  \n\t"), None);
        assert_eq!(WorktreeName::proposed("日本語").0, "session");
    }

    #[test]
    fn a_hostile_name_becomes_a_plain_one_that_git_takes_for_a_branch_and_a_folder() {
        for (typed, expected) in [
            ("--force", Some("force")),
            ("-b main", Some("b-main")),
            ("with spaces here", Some("with-spaces-here")),
            ("../../etc/passwd", Some("etc-passwd")),
            ("~user", Some("user")),
            ("refs:heads", Some("refs-heads")),
            ("HEAD@{1}", Some("head-1")),
            ("name.lock", Some("name-lock")),
            ("a\u{202e}b\u{0}c", Some("a-b-c")),
            ("-", None),
        ] {
            assert_eq!(named(typed).as_deref(), expected, "{typed:?}");
        }
        let long = named(&"a".repeat(300)).unwrap();
        assert_eq!(long.len(), MOST_NAME_CHARACTERS);
        let many = named(&"word ".repeat(60)).unwrap();
        assert_eq!(many, "word-word-word-word-word");

        for name in [long, many] {
            assert!(name.chars().all(|character| character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == JOINER));
            assert!(!name.starts_with(JOINER) && !name.ends_with(JOINER));
            assert!(!name.contains("--"));
        }
    }

    #[test]
    fn a_numbered_name_keeps_within_the_limit_and_the_branch_carries_the_prefix() {
        let long = WorktreeName::of(&"b".repeat(80)).unwrap();
        assert_eq!(long.numbered(2).0, format!("{}-2", "b".repeat(38)));
        let short = WorktreeName::of("fix tests").unwrap();
        assert_eq!(short.numbered(3).0, "fix-tests-3");
        assert_eq!(short.branch(), "blossom/fix-tests");
        assert_eq!(WorktreeName::of_branch("blossom/fix-tests"), Some(short));
        assert_eq!(WorktreeName::of_branch("blossom/Fix"), None);
        assert_eq!(WorktreeName::of_branch("main"), None);
    }
}
