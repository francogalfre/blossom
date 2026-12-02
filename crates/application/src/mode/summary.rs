use blossom_domain::priority::Priority;
use blossom_domain::session::Session;

use super::CurrentStage;
use crate::project::Project;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSummary {
    pub project: Project,
    pub session_count: usize,
    pub is_run: bool,
    pub priority: Priority,
    pub stage: Option<CurrentStage>,
    pub failed_count: usize,
    pub is_open: bool,
}

impl ProjectSummary {
    pub fn project(
        state: &NotchState,
        project: Project,
        sessions: &[&Session],
        is_open: bool,
    ) -> Self {
        let priorities: Vec<Priority> = sessions
            .iter()
            .map(|session| state.priority_of(session))
            .collect();
        let priority = priorities
            .iter()
            .copied()
            .max_by_key(|priority| urgency(*priority))
            .unwrap_or(Priority::Routine);
        let stage = sessions
            .iter()
            .zip(&priorities)
            .filter(|(_, session_priority)| **session_priority == Priority::Routine)
            .filter_map(|(session, _)| CurrentStage::of(session))
            .max_by(|first, second| {
                (first.position * second.count).cmp(&(second.position * first.count))
            })
            .filter(|_| priority == Priority::Routine);

        Self {
            project,
            session_count: sessions.len(),
            is_run: sessions.iter().any(|session| !session.stages.is_empty()),
            priority,
            stage,
            failed_count: priorities
                .iter()
                .filter(|session_priority| **session_priority == Priority::Failed)
                .count(),
            is_open,
        }
    }
}

fn urgency(priority: Priority) -> u8 {
    match priority {
        Priority::Done => 0,
        Priority::Routine => 1,
        Priority::Failed => 2,
        Priority::NeedsYou => 3,
    }
}
