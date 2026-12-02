mod change;

use blossom_domain::request;
use change::FileChange;

#[derive(uniffi::Enum)]
pub enum RequestContent {
    Changes {
        changes: Vec<FileChange>,
        is_cut: bool,
    },
    Command {
        text: String,
        is_cut: bool,
    },
    Plan {
        markdown: String,
        is_cut: bool,
    },
}

impl From<request::RequestContent> for RequestContent {
    fn from(content: request::RequestContent) -> Self {
        let is_cut = content.is_cut();
        match content.body().clone() {
            request::ContentBody::Changes(changes) => Self::Changes {
                changes: changes.into_iter().map(FileChange::from).collect(),
                is_cut,
            },
            request::ContentBody::Command(text) => Self::Command { text, is_cut },
            request::ContentBody::Plan(markdown) => Self::Plan { markdown, is_cut },
        }
    }
}
