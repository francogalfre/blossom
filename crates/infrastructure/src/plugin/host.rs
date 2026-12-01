use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use blossom_application::plugin::PluginTask;
use blossom_application::ports::{EventSink, PluginHost};

use super::folder::PluginFolder;
use super::loader;

pub struct ExtismPluginHost {
    folder: PluginFolder,
    installs: Mutex<Option<Sender<PathBuf>>>,
}

impl ExtismPluginHost {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder: PluginFolder::new(folder),
            installs: Mutex::new(None),
        }
    }
}

impl PluginHost for ExtismPluginHost {
    fn start(&self, sink: EventSink) {
        *lock(&self.installs) = Some(loader::start(self.folder.clone(), sink));
    }

    fn perform(&self, task: PluginTask) {
        match task {
            PluginTask::Install(source) => {
                if let Some(installs) = lock(&self.installs).as_ref() {
                    let _ = installs.send(source);
                }
            }
            PluginTask::Remove(identifier) => self.folder.remove(&identifier),
        }
    }
}

fn lock<Locked>(mutex: &Mutex<Locked>) -> MutexGuard<'_, Locked> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
