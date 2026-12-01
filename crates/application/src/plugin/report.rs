use super::{Answer, PluginDescription, PluginFailure, PluginIdentifier, Question, Rejection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginReport {
    Found(Vec<PluginIdentifier>),
    Described {
        identifier: PluginIdentifier,
        outcome: Result<PluginDescription, PluginFailure>,
    },
    Installed {
        identifier: PluginIdentifier,
        description: PluginDescription,
    },
    Rejected(Rejection),
    Answered {
        identifier: PluginIdentifier,
        question: Question,
        outcome: Result<Answer, PluginFailure>,
    },
}
