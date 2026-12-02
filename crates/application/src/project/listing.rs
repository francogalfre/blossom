use blossom_domain::session::Session;

use super::{LEAST_GROUPED_SESSIONS, Project};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing<'state> {
    Alone(&'state Session),
    Grouped(Project, Vec<&'state Session>),
}

impl<'state> Listing<'state> {
    pub fn of(sessions: impl IntoIterator<Item = &'state Session>) -> Vec<Self> {
        let sessions: Vec<&Session> = sessions.into_iter().collect();
        let mut listings: Vec<Self> = Vec::new();
        for session in &sessions {
            let Some(project) = Project::of(session) else {
                listings.push(Self::Alone(session));
                continue;
            };
            let is_listed = listings
                .iter()
                .any(|listing| matches!(listing, Self::Grouped(listed, _) if *listed == project));
            if is_listed {
                continue;
            }
            let together: Vec<&Session> = sessions
                .iter()
                .copied()
                .filter(|other| project.holds(other))
                .collect();
            if together.len() >= LEAST_GROUPED_SESSIONS {
                listings.push(Self::Grouped(project, together));
            } else {
                listings.push(Self::Alone(session));
            }
        }
        listings
    }
}
