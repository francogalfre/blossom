use crate::state::ToastIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    ToastElapsed(ToastIdentifier),
    CueElapsed(u64),
    FullScreenChanged { is_in_front: bool },
    ScreenFillingChanged { is_in_front: bool },
    PointerOverToastChanged { is_over: bool },
    IndicatorsAged { round: u64 },
}
