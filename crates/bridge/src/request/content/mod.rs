mod change;
mod line;
mod plan;

use blossom_domain::request;
use change::FileChange;
use plan::PlanBlock;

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
        blocks: Vec<PlanBlock>,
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
            request::ContentBody::Plan(markdown) => Self::Plan {
                blocks: request::blocks_of(&markdown)
                    .into_iter()
                    .map(PlanBlock::from)
                    .collect(),
                is_cut,
            },
        }
    }
}
