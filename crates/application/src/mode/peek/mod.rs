mod activity;
mod entry;
mod group;
mod limits;
mod member;
mod project;
mod renaming;
mod row;
mod shared;

pub use activity::ActivityLine;
pub use entry::PeekEntry;
pub use group::PeekGroup;
pub use limits::PeekLimits;
pub use member::ProjectMember;
pub use project::ProjectRow;
pub use renaming::ShownRenaming;
pub use row::SessionRow;
pub use shared::PeekProject;

use super::{ProjectSummary, ShownLimit};
use crate::fresh::changes::is_offered;
use crate::preferences::PeekGrouping;
use crate::project::Listing;
use crate::state::{NotchState, PeekSelection, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peek {
    pub listing: PeekListing,
    pub session_count: usize,
    pub renaming: Option<ShownRenaming>,
    pub has_opened_by_itself: bool,
    pub offers_a_new_session: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeekListing {
    Agents(Vec<PeekGroup>),
    Projects {
        projects: Vec<PeekProject>,
        limits: Vec<PeekLimits>,
    },
}

impl Peek {
    pub fn project(state: &NotchState) -> Self {
        let pending = PendingRequest::all(state);
        let listing = match state.preferences.peek_grouping {
            PeekGrouping::Agent => PeekListing::Agents(groups(state, &pending)),
            PeekGrouping::Project => PeekListing::Projects {
                projects: PeekProject::all(state, &pending),
                limits: limits(state),
            },
        };

        Self {
            listing,
            session_count: state
                .sessions
                .iter()
                .filter(|session| state.agent_of(session).is_some())
                .count(),
            renaming: ShownRenaming::project(state),
            has_opened_by_itself: state.has_panel_opened_by_itself,
            offers_a_new_session: is_offered(state),
        }
    }

    pub fn selections(&self) -> Vec<(PeekSelection, bool)> {
        match &self.listing {
            PeekListing::Agents(groups) => groups
                .iter()
                .flat_map(|group| &group.entries)
                .flat_map(PeekEntry::selections)
                .collect(),
            PeekListing::Projects { projects, .. } => {
                projects.iter().flat_map(PeekProject::selections).collect()
            }
        }
    }
}

#[cfg(test)]
impl PeekListing {
    pub fn agent_groups(&self) -> Vec<PeekGroup> {
        let Self::Agents(groups) = self else {
            panic!("peek is grouped by project");
        };
        groups.clone()
    }

    pub fn projects(&self) -> Vec<PeekProject> {
        let Self::Projects { projects, .. } = self else {
            panic!("peek is grouped by agent");
        };
        projects.clone()
    }
}

fn groups(state: &NotchState, pending: &[PendingRequest]) -> Vec<PeekGroup> {
    state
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
                        PeekEntry::Session(SessionRow::project(state, pending, session))
                    }
                    Listing::Grouped(project, grouped) => {
                        let is_open = state.open_projects.contains(&project);
                        let rows = if is_open {
                            grouped
                                .iter()
                                .map(|session| SessionRow {
                                    title: session.current_title().cloned(),
                                    ..SessionRow::project(state, pending, session)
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
        .collect()
}

fn limits(state: &NotchState) -> Vec<PeekLimits> {
    state
        .agents
        .iter()
        .filter(|agent| {
            state
                .sessions
                .iter()
                .any(|session| session.agent_identifier == agent.identifier)
        })
        .map(|agent| PeekLimits {
            agent: agent.clone(),
            limits: ShownLimit::of(state, &agent.identifier),
        })
        .filter(|line| !line.limits.is_empty())
        .collect()
}
