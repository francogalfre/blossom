use blossom_application::ports::StorageError;
use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum CoreError {
    #[error(transparent)]
    Storage(#[from] StorageError),
}
