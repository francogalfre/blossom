mod body;
mod change;
mod difference;
mod plan;

pub use body::ContentBody;
pub use change::FileChange;
pub use difference::{ChangedLine, Difference};
pub use plan::{BlockKind, ItemMarker, PlanBlock, Span, SpanStyle, blocks_of};

use crate::text::{hides_or_reorders, is_blank};

pub const MOST_CONTENT_CHARACTERS: usize = 65_536;
pub const MOST_CONTENT_LINES: usize = 2_000;
pub const LONGEST_CONTENT_LINE: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContent {
    body: ContentBody,
    is_cut: bool,
}

#[derive(Default)]
struct Allowance {
    characters: usize,
    lines: usize,
    is_cut: bool,
}

impl RequestContent {
    pub fn read(body: ContentBody) -> Option<Self> {
        let mut allowance = Allowance::default();
        let body = match body {
            ContentBody::Changes(changes) => {
                let mut kept = Vec::new();
                for change in changes {
                    if allowance.is_spent() {
                        allowance.is_cut = true;
                        break;
                    }
                    kept.push(FileChange {
                        file_name: change.file_name,
                        before: change.before.map(|before| allowance.keep(&before)),
                        after: allowance.keep(&change.after),
                    });
                }
                (!kept.is_empty()).then_some(ContentBody::Changes(kept))?
            }
            ContentBody::Command(text) => {
                ContentBody::Command(allowance.keep(&text)).filter_blank()?
            }
            ContentBody::Plan(text) => ContentBody::Plan(allowance.keep(&text)).filter_blank()?,
        };
        Some(Self {
            body,
            is_cut: allowance.is_cut,
        })
    }

    pub fn body(&self) -> &ContentBody {
        &self.body
    }

    pub fn is_cut(&self) -> bool {
        self.is_cut
    }
}

impl ContentBody {
    fn filter_blank(self) -> Option<Self> {
        match &self {
            Self::Command(text) | Self::Plan(text) if is_blank(text) => None,
            _ => Some(self),
        }
    }
}

impl Allowance {
    fn is_spent(&self) -> bool {
        self.characters == MOST_CONTENT_CHARACTERS || self.lines == MOST_CONTENT_LINES
    }

    fn keep(&mut self, text: &str) -> String {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut kept = String::new();
        for (index, line) in text.split('\n').enumerate() {
            if self.is_spent() {
                self.is_cut = true;
                break;
            }
            if index > 0 {
                kept.push('\n');
            }
            self.lines += 1;
            for (position, character) in line.chars().enumerate() {
                if position == LONGEST_CONTENT_LINE || self.characters == MOST_CONTENT_CHARACTERS {
                    self.is_cut = true;
                    break;
                }
                self.characters += 1;
                if character != '\t' && (character.is_control() || hides_or_reorders(character)) {
                    kept.push_str(&character.escape_unicode().to_string());
                } else {
                    kept.push(character);
                }
            }
        }
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_change_is_kept_whole() {
        let content = RequestContent::read(ContentBody::Changes(vec![change(
            Some("fn a() {}\n"),
            "fn b() {}\n",
        )]))
        .expect("a change is content");

        assert_eq!(
            content.body(),
            &ContentBody::Changes(vec![change(Some("fn a() {}\n"), "fn b() {}\n")])
        );
        assert!(!content.is_cut());
    }

    #[test]
    fn control_characters_and_those_that_reorder_text_are_shown_by_their_code() {
        let content = RequestContent::read(ContentBody::Command(
            "rm\u{1b}[2J \u{202e}fdp.\tx\r\ny".to_owned(),
        ))
        .expect("a command is content");

        assert_eq!(
            content.body(),
            &ContentBody::Command("rm\\u{1b}[2J \\u{202e}fdp.\tx\ny".to_owned())
        );
    }

    #[test]
    fn a_long_line_is_cut_and_says_so() {
        let line = "x".repeat(LONGEST_CONTENT_LINE + 5);
        let content =
            RequestContent::read(ContentBody::Plan(format!("{line}\nnext"))).expect("content");

        assert_eq!(
            content.body(),
            &ContentBody::Plan(format!("{}\nnext", "x".repeat(LONGEST_CONTENT_LINE)))
        );
        assert!(content.is_cut());
    }

    #[test]
    fn lines_past_the_limit_are_dropped_and_the_content_says_it_was_cut() {
        let text = vec!["line"; MOST_CONTENT_LINES + 1].join("\n");
        let content = RequestContent::read(ContentBody::Plan(text)).expect("content");

        let ContentBody::Plan(kept) = content.body() else {
            panic!("a plan stays a plan");
        };
        assert_eq!(kept.lines().count(), MOST_CONTENT_LINES);
        assert!(content.is_cut());
        let exact = vec!["line"; MOST_CONTENT_LINES].join("\n");
        assert!(
            !RequestContent::read(ContentBody::Plan(exact))
                .unwrap()
                .is_cut()
        );
    }

    #[test]
    fn characters_past_the_limit_are_dropped_across_the_changes_of_a_request() {
        let long = vec!["y".repeat(LONGEST_CONTENT_LINE); 40].join("\n");
        let changes = (0..3).map(|_| change(None, &long)).collect();
        let content = RequestContent::read(ContentBody::Changes(changes)).expect("content");

        let ContentBody::Changes(kept) = content.body() else {
            panic!("changes stay changes");
        };
        let characters: usize = kept
            .iter()
            .map(|change| {
                change
                    .after
                    .chars()
                    .filter(|character| *character == 'y')
                    .count()
            })
            .sum();
        assert_eq!(characters, MOST_CONTENT_CHARACTERS);
        assert_eq!(kept.len(), 2);
        assert!(content.is_cut());
    }

    #[test]
    fn a_blank_command_and_no_change_are_no_content() {
        assert_eq!(
            RequestContent::read(ContentBody::Command(" \n".to_owned())),
            None
        );
        assert_eq!(RequestContent::read(ContentBody::Changes(Vec::new())), None);
    }

    fn change(before: Option<&str>, after: &str) -> FileChange {
        FileChange {
            file_name: "main.rs".to_owned(),
            before: before.map(str::to_owned),
            after: after.to_owned(),
        }
    }
}
