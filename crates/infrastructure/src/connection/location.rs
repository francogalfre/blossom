use blossom_application::connection::IncludedAdapter;

use super::hooks::{Layout, Shape};

pub(super) struct Location {
    pub(super) folders: &'static [&'static str],
    pub(super) shape: Shape,
}

impl Location {
    pub(super) fn of(adapter: IncludedAdapter) -> Self {
        let (folders, shape): (&'static [&'static str], Shape) = match adapter {
            IncludedAdapter::Claude => (&[".claude/local"], Shape::Grouped),
            IncludedAdapter::Codex | IncludedAdapter::Gemini | IncludedAdapter::Actions => {
                (&[], Shape::Grouped)
            }
            IncludedAdapter::Cursor => (&[], Shape::Flat),
            IncludedAdapter::OpenCode => (&[".opencode/bin"], Shape::Grouped),
        };
        Self { folders, shape }
    }

    pub(super) fn layout(&self, adapter: IncludedAdapter) -> Layout {
        Layout {
            marker: format!(
                "--unix-socket \"$HOME/Library/Application Support/Blossom/{}/socket\"",
                adapter.name()
            ),
            shape: self.shape,
        }
    }
}
