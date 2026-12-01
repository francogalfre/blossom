use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;

use blossom_application::event::Event;
use blossom_application::plugin::{
    PluginDescription, PluginFailure, PluginIdentifier, PluginReport, PluginTask, Rejection,
};
use blossom_application::ports::{EventSink, PluginHost};

use super::folder::PluginFolder;
use super::naming::identifier_for;
use super::text::flattened;
use super::{module, sandbox};

const MAXIMUM_FILE_NAME_LENGTH: usize = 255;

pub struct ExtismPluginHost {
    folder: PluginFolder,
    sink: Mutex<Option<EventSink>>,
}

impl ExtismPluginHost {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder: PluginFolder::new(folder),
            sink: Mutex::new(None),
        }
    }
}

impl PluginHost for ExtismPluginHost {
    fn start(&self, sink: EventSink) {
        *self.sink.lock().unwrap_or_else(PoisonError::into_inner) = Some(sink.clone());
        let folder = self.folder.clone();
        thread::spawn(move || discover(&folder, &sink));
    }

    fn perform(&self, task: PluginTask) {
        match task {
            PluginTask::Install(source) => {
                let sink = self
                    .sink
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone();
                if let Some(sink) = sink {
                    let folder = self.folder.clone();
                    thread::spawn(move || sink(report(install(&folder, &source), &source)));
                }
            }
            PluginTask::Remove(identifier) => self.folder.remove(&identifier),
        }
    }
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
