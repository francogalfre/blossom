use blossom_application::mode;

use super::limit::PlanLimit;
use crate::ear::Badge;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Toast {
    pub identifier: u64,
    pub arrival: u64,
    pub agent: Tile,
    pub badge: Badge,
    pub line: Option<String>,
    pub stage: Option<String>,
    pub is_run: bool,
    pub hold_milliseconds: u64,
    pub is_held: bool,
    pub worked_seconds: Option<u64>,
    pub limit: Option<PlanLimit>,
}

impl From<mode::ShownToast> for Toast {
    fn from(toast: mode::ShownToast) -> Self {
        Self {
            identifier: toast.identifier.0,
            arrival: toast.arrival.0,
            agent: toast.agent.into(),
            badge: toast.kind.into(),
            line: toast.line,
            stage: toast.stage,
            is_run: toast.is_run,
            hold_milliseconds: u64::try_from(toast.hold.as_millis()).unwrap_or(u64::MAX),
            is_held: toast.is_held,
            worked_seconds: toast.worked.map(|worked| worked.as_secs()),
            limit: toast.limit.map(PlanLimit::from),
        }
    }
}
