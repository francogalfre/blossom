use super::ToastKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    pub number: u64,
    pub kind: ToastKind,
}
