use blossom_application::mode;

use crate::mode::limit::PlanLimit;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct PeekLimits {
    pub agent: Tile,
    pub limits: Vec<PlanLimit>,
}

impl From<mode::PeekLimits> for PeekLimits {
    fn from(line: mode::PeekLimits) -> Self {
        Self {
            agent: line.agent.into(),
            limits: line.limits.into_iter().map(PlanLimit::from).collect(),
        }
    }
}
