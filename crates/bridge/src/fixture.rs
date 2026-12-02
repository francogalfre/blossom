use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use crate::core::Core;
use crate::observer::StateObserver;
use crate::snapshot::Snapshot;

const PATIENCE: Duration = Duration::from_secs(60);

pub(crate) struct TemporaryFolder(pub(crate) PathBuf);

impl TemporaryFolder {
    pub(crate) fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("blossom-bridge-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) struct Snapshots(Receiver<Snapshot>);

impl Snapshots {
    pub(crate) fn of(core: &Core) -> Self {
        let (sender, receiver) = mpsc::channel();
        core.subscribe(Arc::new(Forwarder(sender)));
        Self(receiver)
    }

    pub(crate) fn until(&self, is_expected: impl Fn(&Snapshot) -> bool) -> Snapshot {
        loop {
            let snapshot = self
                .0
                .recv_timeout(PATIENCE)
                .expect("the core never delivered the expected snapshot");
            if is_expected(&snapshot) {
                return snapshot;
            }
        }
    }
}

struct Forwarder(Sender<Snapshot>);

impl StateObserver for Forwarder {
    fn state_changed(&self, snapshot: Snapshot) {
        let _ = self.0.send(snapshot);
    }
}
