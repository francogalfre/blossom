use crate::ear::Ear;

#[uniffi::export(with_foreign)]
pub trait StateObserver: Send + Sync {
    fn state_changed(&self, ear: Ear);
}
