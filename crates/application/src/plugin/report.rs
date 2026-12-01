use super::{
    Answer, FolderName, FolderRefusal, PluginDescription, PluginFailure, PluginIdentifier,
    Question, Rejection,
};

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
    Admitted {
        identifier: PluginIdentifier,
        description: PluginDescription,
    },
    Rejected(Rejection),
    Unadmitted(Rejection),
    Answered {
        identifier: PluginIdentifier,
        generation: u64,
        question: Question,
        outcome: Result<Answer, PluginFailure>,
    },
    CredentialKept {
        identifier: PluginIdentifier,
        host: String,
        is_kept: bool,
    },
    Chosen {
        identifier: PluginIdentifier,
        generation: u64,
        folder: FolderName,
        outcome: Result<String, FolderRefusal>,
    },
}
