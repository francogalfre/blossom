use crate::snapshot::Snapshot;

#[uniffi::export(with_foreign)]
pub trait StateObserver: Send + Sync {
    fn state_changed(&self, snapshot: Snapshot);
}
