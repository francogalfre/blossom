use blossom_application::mode;

use crate::ear::Badge;
use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Toast {
    pub identifier: u64,
    pub agent: Tile,
    pub badge: Badge,
    pub stage: Option<String>,
}

impl From<mode::ShownToast> for Toast {
    fn from(toast: mode::ShownToast) -> Self {
        Self {
            identifier: toast.identifier.0,
            agent: toast.agent.into(),
            badge: toast.kind.into(),
            stage: toast.stage,
        }
    }
}
