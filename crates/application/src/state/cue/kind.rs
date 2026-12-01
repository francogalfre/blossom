use crate::state::ToastKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueKind {
    Said(ToastKind),
    Approval,
}
