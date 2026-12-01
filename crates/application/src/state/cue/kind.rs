use crate::state::ToastKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueKind {
    Said(ToastKind),
    Approval,
}

impl CueKind {
    pub fn sound(self) -> Option<ToastKind> {
        match self {
            Self::Said(kind) => Some(kind),
            Self::Approval => None,
        }
    }
}
