mod kind;

use blossom_application::mode;
use kind::ToastKind;

use crate::tile::Tile;

#[derive(uniffi::Record)]
pub struct Toast {
    pub agent: Tile,
    pub kind: ToastKind,
}

impl From<mode::ShownToast> for Toast {
    fn from(toast: mode::ShownToast) -> Self {
        Self {
            agent: toast.agent.into(),
            kind: toast.kind.into(),
        }
    }
}
