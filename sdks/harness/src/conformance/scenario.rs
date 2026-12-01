use super::behavior::Behavior;
use super::content::{
    self, MEBIBYTE, answered, binary_text, deep_json, full_json, hostile_json, plain,
};
use super::layout::Layout;
use super::variation::Variation;

const ROUNDS: usize = 2;
const STATUSES: [u16; 9] = [301, 400, 401, 403, 404, 429, 500, 503, 200];

pub(super) struct Scenario {
    pub(super) name: &'static str,
    pub(super) layout: Layout,
    pub(super) variation: Variation,
    pub(super) behavior: Behavior,
    pub(super) rounds: usize,
}

impl Scenario {
    pub(super) fn project() -> Self {
        Self::reading("a project", Layout::Project)
    }

    pub(super) fn changed_where_it_may_not_read() -> Self {
        Self {
            variation: Variation {
                changes_what_it_may_not_read: true,
                ..Variation::default()
            },
            ..Self::reading(
                "a project whose hidden files and secrets changed",
                Layout::Project,
            )
        }
    }

    pub(super) fn changed_where_it_may_read() -> Self {
        Self {
            variation: Variation {
                changes_what_it_may_read: true,
                ..Variation::default()
            },
            ..Self::reading("a project whose files changed", Layout::Project)
        }
    }

    pub(super) fn files() -> Vec<Self> {
        vec![
            Self::reading("nothing at its paths", Layout::Missing),
            Self::reading("files cut in half", Layout::Broken),
            Self::reading("binary files", Layout::Binary),
            Self::reading("files of 1 MiB", Layout::Full),
            Self::reading("files past 2 MiB", Layout::Oversized),
            Self::reading("names and text that hide or reorder", Layout::Strange),
            Self::reading("a folder of 4 100 entries", Layout::Crowded),
            Self::reading("thousands of folders, a hundred deep", Layout::Sprawling),
            Self::reading("links that lead out of the folder", Layout::Escaping),
            Self::reading(
                "a folder for a file and a file for a folder",
                Layout::Swapped,
            ),
        ]
    }

    pub(super) fn network() -> Vec<Self> {
        let hostile = hostile_json();
        let broken = hostile.chars().take(hostile.chars().count() / 2).collect();
        vec![
            Self::reaching(
                "answers cut in half",
                Behavior::Answering(answered(200, broken)),
            ),
            Self::reaching(
                "answers of 1 MiB",
                Behavior::Answering(answered(200, full_json(MEBIBYTE))),
            ),
            Self::reaching(
                "answers past 1 MiB",
                Behavior::Answering(answered(200, full_json(MEBIBYTE + 1))),
            ),
            Self::reaching(
                "answers nested deep",
                Behavior::Answering(answered(200, deep_json())),
            ),
            Self::reaching(
                "answers that hide or reorder",
                Behavior::Answering(answered(200, hostile_json())),
            ),
            Self::reaching(
                "binary answers",
                Behavior::Answering(answered(200, binary_text())),
            ),
            Self::reaching(
                "a rate limit",
                Behavior::Answering(answered(429, hostile_json())),
            ),
            Self::reaching(
                "a server error",
                Behavior::Answering(answered(500, content::hostile())),
            ),
            Self::reaching(
                "every status in turn",
                Behavior::Rotating(
                    STATUSES
                        .iter()
                        .map(|status| answered(*status, String::new()))
                        .collect(),
                ),
            ),
            Self::reaching("requests that fail", Behavior::Refusing),
            Self {
                rounds: 1,
                ..Self::reaching("a server that never answers in time", Behavior::Silent)
            },
        ]
    }

    fn reading(name: &'static str, layout: Layout) -> Self {
        Self {
            name,
            layout,
            variation: Variation::default(),
            behavior: Behavior::Answering(plain()),
            rounds: ROUNDS,
        }
    }

    fn reaching(name: &'static str, behavior: Behavior) -> Self {
        Self {
            behavior,
            ..Self::reading(name, Layout::Project)
        }
    }
}
