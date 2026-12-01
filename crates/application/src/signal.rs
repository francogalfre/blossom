use crate::state::ToastIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    ToastElapsed(ToastIdentifier),
    FullScreenChanged { is_in_front: bool },
    IndicatorsAged { round: u64 },
}
