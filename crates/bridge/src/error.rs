use blossom_application::notch::StartError;
use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum CoreError {
    #[error(transparent)]
    Start(#[from] StartError),
}
