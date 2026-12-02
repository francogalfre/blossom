use blossom_application::signal;
use blossom_application::state::ToastIdentifier;

#[derive(uniffi::Enum)]
pub enum Signal {
    ToastElapsed { toast_identifier: u64 },
    CueElapsed { number: u64 },
    FullScreenChanged { is_in_front: bool },
    ScreenFillingChanged { is_in_front: bool },
    PluginIndicatorsAged { round: u64 },
}

impl From<Signal> for signal::Signal {
    fn from(signal: Signal) -> Self {
        match signal {
            Signal::ToastElapsed { toast_identifier } => {
                Self::ToastElapsed(ToastIdentifier(toast_identifier))
            }
            Signal::CueElapsed { number } => Self::CueElapsed(number),
            Signal::FullScreenChanged { is_in_front } => Self::FullScreenChanged { is_in_front },
            Signal::ScreenFillingChanged { is_in_front } => {
                Self::ScreenFillingChanged { is_in_front }
            }
            Signal::PluginIndicatorsAged { round } => Self::IndicatorsAged { round },
        }
    }
}
