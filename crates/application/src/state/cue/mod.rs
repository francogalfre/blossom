mod kind;

pub use kind::CueKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    pub number: u64,
    pub kind: CueKind,
}
