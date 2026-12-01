use blossom_application::mode;

use crate::ear::Badge;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Toast {
    pub identifier: u64,
    pub agent: Tile,
    pub badge: Badge,
    pub line: Option<String>,
    pub stage: Option<String>,
    pub is_run: bool,
}

impl From<mode::ShownToast> for Toast {
    fn from(toast: mode::ShownToast) -> Self {
        Self {
            identifier: toast.identifier.0,
            agent: toast.agent.into(),
            badge: toast.kind.into(),
            line: toast.line,
            stage: toast.stage,
            is_run: toast.is_run,
        }
    }
}
