use std::path::Path;

use blossom_domain::request::{ContentBody, FileChange, RequestContent};
use blossom_protocol::acting::ContentBlock;
use blossom_protocol::permission::{ToolCallContent, ToolKind};

use super::line::one_line;

const LONGEST_FILE_NAME: usize = 120;

pub(super) fn content_of(
    kind: Option<ToolKind>,
    content: Vec<ToolCallContent>,
) -> Option<RequestContent> {
    let mut changes = Vec::new();
    let mut texts = Vec::new();
    for entry in content {
        match entry {
            ToolCallContent::Diff {
                path,
                old_text,
                new_text,
            } => changes.extend(file_name_of(&path).map(|file_name| FileChange {
                file_name,
                before: old_text,
                after: new_text,
            })),
            ToolCallContent::Content {
                content: ContentBlock::Text { text },
            } => texts.push(text),
        }
    }
    let body = if changes.is_empty() {
        let text = texts.join("\n");
        match kind {
            Some(ToolKind::Execute) => ContentBody::Command(text),
            Some(ToolKind::SwitchMode) => ContentBody::Plan(text),
            _ => return None,
        }
    } else {
        ContentBody::Changes(changes)
    };
    RequestContent::read(body)
}

fn file_name_of(path: &str) -> Option<String> {
    let name = Path::new(path).file_name()?.to_str()?;
    one_line(name, LONGEST_FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs_are_changes_named_by_their_file_without_its_folder() {
        let content = content_of(
            Some(ToolKind::Edit),
            vec![
                diff("/Users/you/blossom/src/main.rs", Some("a"), "b"),
                diff("/Users/you/blossom/new.rs", None, "c"),
                diff("/", None, "lost"),
            ],
        )
        .expect("two changes");

        assert_eq!(
            content.body(),
            &ContentBody::Changes(vec![
                FileChange {
                    file_name: "main.rs".to_owned(),
                    before: Some("a".to_owned()),
                    after: "b".to_owned(),
                },
                FileChange {
                    file_name: "new.rs".to_owned(),
                    before: None,
                    after: "c".to_owned(),
                },
            ])
        );
    }

    #[test]
    fn text_is_a_command_or_a_plan_only_by_the_kind_of_its_call() {
        let text = || vec![block("## Plan\n1. Read")];

        assert_eq!(
            content_of(Some(ToolKind::Execute), text()).map(|content| content.body().clone()),
            Some(ContentBody::Command("## Plan\n1. Read".to_owned()))
        );
        assert_eq!(
            content_of(Some(ToolKind::SwitchMode), text()).map(|content| content.body().clone()),
            Some(ContentBody::Plan("## Plan\n1. Read".to_owned()))
        );
        assert_eq!(content_of(Some(ToolKind::Fetch), text()), None);
        assert_eq!(content_of(None, text()), None);
        assert_eq!(content_of(Some(ToolKind::Execute), Vec::new()), None);
    }

    fn diff(path: &str, old_text: Option<&str>, new_text: &str) -> ToolCallContent {
        ToolCallContent::Diff {
            path: path.to_owned(),
            old_text: old_text.map(str::to_owned),
            new_text: new_text.to_owned(),
        }
    }

    fn block(text: &str) -> ToolCallContent {
        ToolCallContent::Content {
            content: ContentBlock::Text {
                text: text.to_owned(),
            },
        }
    }
}
