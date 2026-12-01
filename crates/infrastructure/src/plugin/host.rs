use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use blossom_application::plugin::{Access, PluginFailure, PluginIdentifier, PluginTask, Question};
use blossom_application::ports::{EventSink, PluginHost};

use super::folder::PluginFolder;
use super::loader;
use super::worker::{Worker, answered};

pub struct ExtismPluginHost {
    folder: PluginFolder,
    home: Option<PathBuf>,
    sink: Mutex<Option<EventSink>>,
    installs: Mutex<Option<Sender<PathBuf>>>,
    workers: Mutex<BTreeMap<PluginIdentifier, Worker>>,
}

impl ExtismPluginHost {
    pub fn new(folder: PathBuf, home: Option<PathBuf>) -> Self {
        Self {
            folder: PluginFolder::new(folder),
            home,
            sink: Mutex::new(None),
            installs: Mutex::new(None),
            workers: Mutex::new(BTreeMap::new()),
        }
    }

    fn ask(&self, identifier: PluginIdentifier, question: Question, access: Access) {
        let sink = lock(&self.sink).clone();
        let (Some(sink), Some(module)) = (sink, self.folder.module(&identifier)) else {
            return;
        };
        let refused = lock(&self.workers)
            .entry(identifier.clone())
            .or_insert_with(|| Worker::start(identifier.clone(), module, self.home.clone()))
            .ask(question, access, sink.clone());
        if let Err(question) = refused {
            thread::spawn(move || {
                sink(answered(
                    identifier,
                    question,
                    Err(PluginFailure::Exhausted),
                ));
            });
        }
    }
}

impl PluginHost for ExtismPluginHost {
    fn start(&self, sink: EventSink) {
        *lock(&self.sink) = Some(sink.clone());
        *lock(&self.installs) = Some(loader::start(self.folder.clone(), sink));
    }

    fn perform(&self, task: PluginTask) {
        match task {
            PluginTask::Install(source) => {
                if let Some(installs) = lock(&self.installs).as_ref() {
                    let _ = installs.send(source);
                }
            }
            PluginTask::Remove(identifier) => {
                lock(&self.workers).remove(&identifier);
                self.folder.remove(&identifier);
            }
            PluginTask::Unload(identifier) => {
                lock(&self.workers).remove(&identifier);
            }
            PluginTask::Ask {
                identifier,
                question,
                access,
            } => self.ask(identifier, question, access),
        }
    }
}

fn lock<Locked>(mutex: &Mutex<Locked>) -> MutexGuard<'_, Locked> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
