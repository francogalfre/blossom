use super::limits::MOST_PROMPT_BYTES;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt(String);

impl Prompt {
    pub fn typed(text: &str) -> Option<Self> {
        let has_words = text.chars().any(|character| !character.is_whitespace());
        (has_words && text.len() <= MOST_PROMPT_BYTES).then(|| Self(text.to_owned()))
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prompt_has_words_and_fits_the_limit() {
        assert_eq!(
            Prompt::typed("Run the tests").map(|prompt| prompt.text().to_owned()),
            Some("Run the tests".to_owned())
        );
        assert_eq!(Prompt::typed(" \n\t"), None);
        assert!(Prompt::typed(&"a".repeat(MOST_PROMPT_BYTES)).is_some());
        assert_eq!(Prompt::typed(&"a".repeat(MOST_PROMPT_BYTES + 1)), None);
    }
}
