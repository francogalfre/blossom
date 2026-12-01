use blossom_application::signal;
use blossom_application::state::ToastIdentifier;

#[derive(uniffi::Enum)]
pub enum Signal {
    ToastElapsed { toast_identifier: u64 },
}

impl From<Signal> for signal::Signal {
    fn from(signal: Signal) -> Self {
        match signal {
            Signal::ToastElapsed { toast_identifier } => {
                Self::ToastElapsed(ToastIdentifier(toast_identifier))
            }
        }
    }
}
