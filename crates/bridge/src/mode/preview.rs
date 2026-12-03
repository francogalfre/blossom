use blossom_application::connection::IncludedAdapter;
use blossom_application::mode;
use blossom_application::state;
use blossom_domain::priority::Priority;
use blossom_domain::session::SessionIdentifier;
use blossom_domain::time::EpochMilliseconds;

use super::peek::SessionRow;
use crate::ear::Ear;

const PREVIEW_SESSION: &str = "preview";

#[derive(uniffi::Record)]
pub struct AppearancePreview {
    pub ear: Ear,
    pub row: SessionRow,
}

#[uniffi::export]
pub fn appearance_preview() -> AppearancePreview {
    AppearancePreview {
        ear: state::Ear {
            tiles: vec![
                IncludedAdapter::Claude.identity(),
                IncludedAdapter::Codex.identity(),
            ],
            overflow_count: 0,
            priority: Priority::Done,
        }
        .into(),
        row: mode::SessionRow {
            identifier: SessionIdentifier(PREVIEW_SESSION.to_owned()),
            title: None,
            branch: None,
            priority: Priority::Done,
            reason: None,
            activity: None,
            since: EpochMilliseconds(0),
            progress: None,
            subagents: None,
            stages: Vec::new(),
            stage: None,
            is_selected: true,
        }
        .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ear::Badge;

    #[test]
    fn the_preview_draws_two_included_agents_that_are_done_and_a_selected_row() {
        let preview = appearance_preview();

        assert_eq!(
            preview
                .ear
                .tiles
                .iter()
                .map(|tile| tile.identifier.as_str())
                .collect::<Vec<_>>(),
            ["claude", "codex"]
        );
        assert!(matches!(preview.ear.badge, Some(Badge::Done)));
        assert!(preview.row.is_selected);
        assert!(matches!(preview.row.badge, Some(Badge::Done)));
    }
}
