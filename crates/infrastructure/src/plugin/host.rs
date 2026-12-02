use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, Changes, PluginFailure, PluginIdentifier, PluginReport, PluginTask, Question, Secret,
    Situation,
};
use blossom_application::ports::{CredentialStore, EventSink, PluginHost};

use super::addition::Addition;
use super::alarms::Alarms;
use super::clock::Clock;
use super::files;
use super::folder::PluginFolder;
use super::internet::Internet;
use super::loader;
use super::local::LocalClock;
use super::network::Network;
use super::surroundings::Surroundings;
use super::worker::{Worker, answered};

pub struct ExtismPluginHost {
    folder: PluginFolder,
    surroundings: Surroundings,
    sink: Mutex<Option<EventSink>>,
    additions: Mutex<Option<Sender<Addition>>>,
    workers: Mutex<BTreeMap<PluginIdentifier, Worker>>,
    alarms: Alarms,
}

impl ExtismPluginHost {
    pub fn new(
        folder: PathBuf,
        home: Option<PathBuf>,
        credentials: Arc<dyn CredentialStore>,
    ) -> Self {
        Self::reaching(
            folder,
            home,
            Arc::new(Internet),
            Arc::new(LocalClock),
            credentials,
        )
    }

    pub fn reaching(
        folder: PathBuf,
        home: Option<PathBuf>,
        network: Arc<dyn Network>,
        clock: Arc<dyn Clock>,
        credentials: Arc<dyn CredentialStore>,
    ) -> Self {
        Self {
            folder: PluginFolder::new(folder),
            surroundings: Surroundings {
                home,
                network,
                clock,
                credentials,
                plugin: None,
            },
            sink: Mutex::new(None),
            additions: Mutex::new(None),
            workers: Mutex::new(BTreeMap::new()),
            alarms: Alarms::default(),
        }
    }

    fn add(&self, addition: Addition) {
        if let Some(additions) = lock(&self.additions).as_ref() {
            let _ = additions.send(addition);
        }
    }

    fn ask(
        &self,
        identifier: PluginIdentifier,
        generation: u64,
        question: Question,
        access: Access,
        situation: Situation,
    ) {
        let sink = lock(&self.sink).clone();
        let (Some(sink), Some(module)) = (sink, self.folder.plugin(&identifier)) else {
            return;
        };
        let mut workers = lock(&self.workers);
        let known = workers.get(&identifier).map(Worker::generation);
        if known.is_some_and(|known| known > generation) {
            return;
        }
        if known.is_some_and(|known| known < generation) {
            workers.remove(&identifier);
        }
        let refused = workers
            .entry(identifier.clone())
            .or_insert_with(|| {
                Worker::start(
                    identifier.clone(),
                    generation,
                    module,
                    self.surroundings.clone(),
                )
            })
            .ask(question, access, situation, sink.clone());
        drop(workers);
        if let Err(question) = refused {
            thread::spawn(move || {
                sink(vec![answered(
                    identifier,
                    generation,
                    question,
                    Err(PluginFailure::Exhausted),
                    Changes::default(),
                )]);
            });
        }
    }
}

impl PluginHost for ExtismPluginHost {
    fn start(&self, sink: EventSink) {
        *lock(&self.sink) = Some(sink.clone());
        self.alarms
            .start(Arc::clone(&self.surroundings.clock), sink.clone());
        *lock(&self.additions) = Some(loader::start(self.folder.clone(), sink));
    }

    fn keep_credential(&self, plugin: &PluginIdentifier, host: &str, secret: &Secret) -> bool {
        self.surroundings.credentials.write(plugin, host, secret)
    }

    fn perform(&self, task: PluginTask) {
        match task {
            PluginTask::Install(source) => self.add(Addition::File(source)),
            PluginTask::Admit { entry, module } => self.add(Addition::Catalog { entry, module }),
            PluginTask::Remove(identifier) => {
                lock(&self.workers).remove(&identifier);
                self.folder.remove(&identifier);
            }
            PluginTask::Unload {
                identifier,
                generation,
            } => {
                let mut workers = lock(&self.workers);
                if workers
                    .get(&identifier)
                    .is_some_and(|worker| worker.generation() < generation)
                {
                    workers.remove(&identifier);
                }
            }
            PluginTask::Ask {
                identifier,
                generation,
                question,
                access,
                situation,
            } => self.ask(identifier, generation, question, access, situation),
            PluginTask::Arm { identifier, at } => self.alarms.arm(identifier, at),
            PluginTask::ForgetCredential { identifier, host } => {
                self.surroundings.credentials.delete(&identifier, &host);
            }
            PluginTask::Choose {
                identifier,
                generation,
                folder,
                path,
            } => {
                let sink = lock(&self.sink).clone();
                let home = self.surroundings.home.clone();
                if let Some(sink) = sink {
                    thread::spawn(move || {
                        let outcome = files::chosen(&path, home.as_deref());
                        sink(vec![Event::PluginReported(PluginReport::Chosen {
                            identifier,
                            generation,
                            folder,
                            outcome,
                        })]);
                    });
                }
            }
        }
    }
}

fn lock<Locked>(mutex: &Mutex<Locked>) -> MutexGuard<'_, Locked> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
