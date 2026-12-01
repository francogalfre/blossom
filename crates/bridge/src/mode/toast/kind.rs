use blossom_application::state;

#[derive(uniffi::Enum)]
pub enum ToastKind {
    NeedsYou,
    Failed,
    Done,
}

impl From<state::ToastKind> for ToastKind {
    fn from(kind: state::ToastKind) -> Self {
        match kind {
            state::ToastKind::NeedsYou => Self::NeedsYou,
            state::ToastKind::Failed => Self::Failed,
            state::ToastKind::Done => Self::Done,
        }
    }
}
