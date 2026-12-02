mod entry;
mod group;
mod project;
mod row;

pub use entry::PeekEntry;
pub use group::PeekGroup;
pub use project::ProjectRow;
pub use row::SessionRow;

use super::{ProjectSummary, ShownLimit};
use crate::project::Listing;
use crate::state::{NotchState, PeekSelection, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peek {
    pub groups: Vec<PeekGroup>,
    pub has_opened_by_itself: bool,
}

impl Peek {
    pub fn project(state: &NotchState) -> Self {
        let pending = PendingRequest::all(state);
        let groups = state
            .agents
            .iter()
            .map(|agent| {
                let sessions: Vec<_> = state
                    .sessions
                    .iter()
                    .filter(|session| session.agent_identifier == agent.identifier)
                    .map(AsRef::as_ref)
                    .collect();
                let entries = Listing::of(sessions.iter().copied())
                    .into_iter()
                    .map(|listing| match listing {
                        Listing::Alone(session) => {
                            PeekEntry::Session(SessionRow::project(state, &pending, session))
                        }
                        Listing::Grouped(project, grouped) => {
                            let is_open = state.open_projects.contains(&project);
                            let rows = if is_open {
                                grouped
                                    .iter()
                                    .map(|session| SessionRow {
                                        title: session.title.clone(),
                                        ..SessionRow::project(state, &pending, session)
                                    })
                                    .collect()
                            } else {
                                Vec::new()
                            };
                            PeekEntry::Project(ProjectRow {
                                is_selected: state.peek_selection
                                    == Some(PeekSelection::Project(project.clone())),
                                summary: ProjectSummary::project(state, project, &grouped, is_open),
                                rows,
                            })
                        }
                    })
                    .collect();
                PeekGroup {
                    agent: agent.clone(),
                    session_count: sessions.len(),
                    entries,
                    limits: ShownLimit::of(state, &agent.identifier),
                }
            })
            .filter(|group| group.session_count > 0)
            .collect();

        Self {
            groups,
            has_opened_by_itself: state.has_panel_opened_by_itself,
        }
    }

    pub fn selections(&self) -> Vec<(PeekSelection, bool)> {
        self.groups
            .iter()
            .flat_map(|group| &group.entries)
            .flat_map(|entry| match entry {
                PeekEntry::Session(row) => vec![row.selection()],
                PeekEntry::Project(project) => {
                    let header = (
                        PeekSelection::Project(project.summary.project.clone()),
                        project.is_selected,
                    );
                    [header]
                        .into_iter()
                        .chain(project.rows.iter().map(SessionRow::selection))
                        .collect()
                }
            })
            .collect()
    }
}
