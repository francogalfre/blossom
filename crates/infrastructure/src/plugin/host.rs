use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    Access, PluginDescription, PluginFailure, PluginIdentifier, PluginReport, PluginTask, Question,
    Rejection,
};
use blossom_application::ports::{EventSink, PluginHost};

use super::folder::PluginFolder;
use super::naming::identifier_for;
use super::text::flattened;
use super::worker::{Worker, answered};
use super::{module, sandbox};

const MAXIMUM_FILE_NAME_LENGTH: usize = 255;

pub struct ExtismPluginHost {
    folder: PluginFolder,
    home: Option<PathBuf>,
    sink: Mutex<Option<EventSink>>,
    workers: Mutex<BTreeMap<PluginIdentifier, Worker>>,
}

impl ExtismPluginHost {
    pub fn new(folder: PathBuf, home: Option<PathBuf>) -> Self {
        Self {
            folder: PluginFolder::new(folder),
            home,
            sink: Mutex::new(None),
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
        let folder = self.folder.clone();
        thread::spawn(move || discover(&folder, &sink));
    }

    fn perform(&self, task: PluginTask) {
        match task {
            PluginTask::Install(source) => {
                if let Some(sink) = lock(&self.sink).clone() {
                    let folder = self.folder.clone();
                    thread::spawn(move || sink(report(install(&folder, &source), &source)));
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

fn discover(folder: &PluginFolder, sink: &EventSink) {
    let Ok(identifiers) = folder.list() else {
        return;
    };
    sink(Event::PluginReported(PluginReport::Found(
        identifiers.clone(),
    )));
    for identifier in identifiers {
        let Some(module) = folder.module(&identifier) else {
            continue;
        };
        let sink = sink.clone();
        thread::spawn(move || {
            sink(Event::PluginReported(PluginReport::Described {
                identifier,
                outcome: module::read(&module).and_then(sandbox::describe),
            }));
        });
    }
}

fn install(
    folder: &PluginFolder,
    source: &Path,
) -> Result<(PluginIdentifier, PluginDescription), PluginFailure> {
    let module = module::read(source)?;
    let description = sandbox::describe(module.clone())?;
    let identifier = identifier_for(&name(source.file_stem()));
    folder
        .store(&identifier, &module)
        .map_err(|error| PluginFailure::NotStored(error.to_string()))?;
    Ok((identifier, description))
}

fn report(
    installation: Result<(PluginIdentifier, PluginDescription), PluginFailure>,
    source: &Path,
) -> Event {
    Event::PluginReported(match installation {
        Ok((identifier, description)) => PluginReport::Installed {
            identifier,
            description,
        },
        Err(failure) => PluginReport::Rejected(Rejection {
            file_name: flattened(&name(source.file_name()), MAXIMUM_FILE_NAME_LENGTH),
            failure,
        }),
    })
}

fn name(part: Option<&std::ffi::OsStr>) -> String {
    part.map(|part| part.to_string_lossy().into_owned())
        .unwrap_or_default()
}
