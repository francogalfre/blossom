use std::path::{Path, PathBuf};

use blossom_application::connection::IncludedAdapter;

use super::hooks::{Layout, Shape};

pub(super) struct Location {
    pub(super) command: &'static str,
    pub(super) folders: &'static [&'static str],
    pub(super) hooks: Option<HooksLocation>,
}

pub(super) struct HooksLocation {
    pub(super) file: &'static str,
    pub(super) shape: Shape,
}

impl Location {
    pub(super) fn of(adapter: IncludedAdapter) -> Self {
        let grouped = |file| {
            Some(HooksLocation {
                file,
                shape: Shape::Grouped,
            })
        };
        match adapter {
            IncludedAdapter::Claude => Self {
                command: "claude",
                folders: &[".claude/local"],
                hooks: grouped(".claude/settings.json"),
            },
            IncludedAdapter::Codex => Self {
                command: "codex",
                folders: &[],
                hooks: grouped(".codex/hooks.json"),
            },
            IncludedAdapter::Gemini => Self {
                command: "gemini",
                folders: &[],
                hooks: grouped(".gemini/settings.json"),
            },
            IncludedAdapter::Cursor => Self {
                command: "cursor-agent",
                folders: &[],
                hooks: Some(HooksLocation {
                    file: ".cursor/hooks.json",
                    shape: Shape::Flat,
                }),
            },
            IncludedAdapter::OpenCode => Self {
                command: "opencode",
                folders: &[".opencode/bin"],
                hooks: None,
            },
            IncludedAdapter::Actions => Self {
                command: "gh",
                folders: &[],
                hooks: None,
            },
        }
    }
}

impl HooksLocation {
    pub(super) fn path(&self, home: &Path) -> PathBuf {
        home.join(self.file)
    }

    pub(super) fn layout(&self, adapter: IncludedAdapter) -> Layout {
        Layout {
            marker: format!("Application Support/Blossom/{}/socket", adapter.name()),
            shape: self.shape,
        }
    }
}
