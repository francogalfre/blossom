use blossom_application::mode;

use super::limit::PlanLimit;
use super::peek::SessionRow;
use crate::changed::SessionChanges;
use crate::step::Step;
use crate::terminal::AgentApplication;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct SessionDetail {
    pub agent: Tile,
    pub row: SessionRow,
    pub can_be_dismissed: bool,
    pub web_address: Option<String>,
    pub can_jump_to_terminal: bool,
    #[uniffi(default = None)]
    pub agent_application: Option<AgentApplication>,
    pub context: Vec<String>,
    pub steps: Vec<Step>,
    pub output: Vec<String>,
    pub limits: Vec<PlanLimit>,
    #[uniffi(default = false)]
    pub can_reply: bool,
    #[uniffi(default = None)]
    pub worktree: Option<String>,
    #[uniffi(default = None)]
    pub changes: Option<SessionChanges>,
}

impl From<mode::SessionDetail> for SessionDetail {
    fn from(detail: mode::SessionDetail) -> Self {
        Self {
            agent: detail.agent.into(),
            row: detail.row.into(),
            can_be_dismissed: detail.can_be_dismissed,
            web_address: detail
                .web_address
                .map(|web_address| web_address.text().to_owned()),
            can_jump_to_terminal: detail.can_jump_to_terminal,
            agent_application: detail.agent_application.map(AgentApplication::from),
            context: detail.context,
            steps: detail.steps.into_iter().map(Step::from).collect(),
            output: detail.output,
            limits: detail.limits.into_iter().map(PlanLimit::from).collect(),
            can_reply: detail.can_reply,
            worktree: detail.worktree,
            changes: detail.changes.map(SessionChanges::from),
        }
    }
}
