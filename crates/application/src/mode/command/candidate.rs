use super::CommandResult;
use crate::command::Command;

pub struct Candidate {
    pub words: String,
    pub result: CommandResult,
}

impl Candidate {
    pub fn of_blossom(words: &str, command: Command, count: Option<usize>, is_on: bool) -> Self {
        Self {
            words: words.to_owned(),
            result: CommandResult {
                command,
                agent: None,
                title: None,
                count,
                is_on,
                is_selected: false,
            },
        }
    }

    pub fn of_plugin(words: String, command: Command, title: Option<String>) -> Self {
        Self {
            words,
            result: CommandResult {
                command,
                agent: None,
                title,
                count: None,
                is_on: false,
                is_selected: false,
            },
        }
    }

    pub fn answers(&self, query: &[String]) -> bool {
        let words = self.words.to_lowercase();
        query.iter().all(|word| words.contains(word.as_str()))
    }
}
