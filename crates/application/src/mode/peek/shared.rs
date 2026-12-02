use blossom_domain::session::Session;
use blossom_domain::time::EpochMilliseconds;

use super::{ProjectMember, SessionRow};
use crate::attention::Attention;
use crate::project::ProjectName;
use crate::state::{NotchState, PeekSelection, PendingRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeekProject {
    pub name: ProjectName,
    pub branch: Option<String>,
    pub session_count: usize,
    pub is_folded: bool,
    pub is_open: bool,
    pub is_selected: bool,
    pub finished_at: Option<EpochMilliseconds>,
    pub members: Vec<ProjectMember>,
}

impl PeekProject {
    pub fn all(state: &NotchState, pending: &[PendingRequest]) -> Vec<Self> {
        let mut names: Vec<ProjectName> = Vec::new();
        for session in &state.sessions {
            let name = ProjectName::of(session);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let mut projects: Vec<(Attention, Self)> = names
            .into_iter()
            .filter_map(|name| Self::project(state, pending, name))
            .collect();
        projects
            .sort_by_key(|(attention, project)| (project.name == ProjectName::Unknown, *attention));
        projects.into_iter().map(|(_, project)| project).collect()
    }

    pub fn selections(&self) -> Vec<(PeekSelection, bool)> {
        let header = self
            .is_folded
            .then(|| (PeekSelection::Folded(self.name.clone()), self.is_selected));
        header
            .into_iter()
            .chain(self.members.iter().map(|member| member.row.selection()))
            .collect()
    }

    fn project(
        state: &NotchState,
        pending: &[PendingRequest],
        name: ProjectName,
    ) -> Option<(Attention, Self)> {
        let mut sessions: Vec<(Attention, &Session)> = name
            .sessions(state)
            .map(|session| (Attention::from(state.priority_of(session)), session))
            .collect();
        let branch = most_shared_branch(sessions.iter().map(|(_, session)| *session));
        sessions.sort_by_key(|(attention, _)| *attention);
        let attention = sessions.first().map(|(attention, _)| *attention)?;
        let is_folded = name.is_folded(state);
        let is_open = state.unfolded_projects.contains(&name);
        let members = if is_folded && !is_open {
            Vec::new()
        } else {
            sessions
                .iter()
                .filter_map(|(_, session)| {
                    let agent = state.agent_of(session)?.clone();
                    let row = SessionRow::project(state, pending, session);
                    Some(ProjectMember {
                        agent,
                        row: SessionRow {
                            title: session.current_title().cloned(),
                            branch: row
                                .branch
                                .clone()
                                .filter(|own| Some(own) != branch.as_ref()),
                            ..row
                        },
                    })
                })
                .collect()
        };
        let project = Self {
            is_selected: state.peek_selection == Some(PeekSelection::Folded(name.clone())),
            name,
            branch,
            session_count: sessions.len(),
            is_folded,
            is_open,
            finished_at: is_folded
                .then(|| sessions.iter().map(|(_, session)| session.since.0).max())
                .flatten()
                .map(EpochMilliseconds),
            members,
        };
        Some((attention, project))
    }
}

fn most_shared_branch<'state>(sessions: impl Iterator<Item = &'state Session>) -> Option<String> {
    let mut counted: Vec<(&String, usize)> = Vec::new();
    for branch in sessions.filter_map(|session| session.branch.as_ref()) {
        match counted.iter_mut().find(|(counted, _)| *counted == branch) {
            Some((_, count)) => *count += 1,
            None => counted.push((branch, 1)),
        }
    }
    counted
        .iter()
        .rev()
        .max_by_key(|(_, count)| *count)
        .map(|(branch, _)| (*branch).clone())
}
