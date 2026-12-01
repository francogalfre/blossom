use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use blossom_application::catalog::CatalogEntry;
use blossom_application::event::Event;
use blossom_application::plugin::{
    PluginDescription, PluginFailure, PluginIdentifier, PluginKind, PluginReport, Rejection,
};
use blossom_application::ports::EventSink;

use super::addition::Addition;
use super::file::{PluginFile, kind_of};
use super::folder::PluginFolder;
use super::naming::identifier_for;
use super::text::{MAXIMUM_DETAIL_LENGTH, flattened};
use super::{module, sandbox};
use crate::catalog::digest;

const DEADLINE: Duration = Duration::from_secs(30);
const MAXIMUM_FILE_NAME_LENGTH: usize = 255;
const NAMELESS_FILE: &str = "the name of the file has no letter or digit to call the plugin by";
const ABANDONED: &str = "the runtime gave up on the module";
const CHANGED: &str = "its bytes are not those the catalog names";

type Loaded = (Vec<u8>, PluginDescription);

pub(super) fn start(folder: PluginFolder, sink: EventSink) -> Sender<Addition> {
    let (additions, picked) = mpsc::channel::<Addition>();
    thread::spawn(move || {
        discover(&folder, &sink);
        for addition in picked {
            match addition {
                Addition::File(source) => install(&folder, source, &sink),
                Addition::Catalog { entry, module } => admit(&folder, entry, module, &sink),
            }
        }
    });
    additions
}

fn discover(folder: &PluginFolder, sink: &EventSink) {
    let Ok(identifiers) = folder.list() else {
        return;
    };
    sink(vec![Event::PluginReported(PluginReport::Found(
        identifiers.clone(),
    ))]);
    for identifier in identifiers {
        let Some(file) = folder.plugin(&identifier) else {
            continue;
        };
        within_the_deadline(
            move || load(&file),
            |outcome| {
                sink(vec![Event::PluginReported(PluginReport::Described {
                    identifier,
                    outcome: outcome.map(|(_, description)| description),
                })]);
            },
        );
    }
}

fn install(folder: &PluginFolder, source: PathBuf, sink: &EventSink) {
    let file_name = flattened(&name(source.file_name()), MAXIMUM_FILE_NAME_LENGTH);
    let identifier = identifier_for(&name(source.file_stem()));
    let kind = kind_of(&source);
    let file = PluginFile { path: source, kind };
    within_the_deadline(
        move || load(&file),
        |loaded| {
            let installed = loaded.and_then(|(module, description)| {
                let identifier = identifier
                    .ok_or_else(|| PluginFailure::Unsupported(NAMELESS_FILE.to_owned()))?;
                folder.store(&identifier, kind, &module).map_err(|error| {
                    PluginFailure::NotStored(flattened(&error.to_string(), MAXIMUM_DETAIL_LENGTH))
                })?;
                Ok((identifier, description))
            });
            sink(vec![report(installed, file_name)]);
        },
    );
}

fn admit(folder: &PluginFolder, entry: Box<CatalogEntry>, module: Arc<[u8]>, sink: &EventSink) {
    let file_name = flattened(
        &format!("{} {}", entry.display_name, entry.version),
        MAXIMUM_FILE_NAME_LENGTH,
    );
    let identifier = entry.identifier.clone();
    within_the_deadline(
        move || admitted(&entry, &module),
        |loaded| {
            let event = match loaded.and_then(|(module, description)| {
                folder
                    .store(&identifier, PluginKind::Module, &module)
                    .map_err(|error| {
                        PluginFailure::NotStored(flattened(
                            &error.to_string(),
                            MAXIMUM_DETAIL_LENGTH,
                        ))
                    })?;
                Ok(description)
            }) {
                Ok(description) => PluginReport::Admitted {
                    identifier,
                    description,
                },
                Err(failure) => PluginReport::Unadmitted(Rejection { file_name, failure }),
            };
            sink(vec![Event::PluginReported(event)]);
        },
    );
}

fn admitted(entry: &CatalogEntry, module: &[u8]) -> Result<Loaded, PluginFailure> {
    if digest(module) != entry.digest {
        return Err(PluginFailure::Mismatched(CHANGED.to_owned()));
    }
    let description = sandbox::describe(PluginKind::Module, module.to_vec())?;
    entry
        .admits(&description)
        .map_err(|detail| PluginFailure::Mismatched(flattened(&detail, MAXIMUM_DETAIL_LENGTH)))?;
    Ok((module.to_vec(), description))
}

fn load(file: &PluginFile) -> Result<Loaded, PluginFailure> {
    let module = module::read(&file.path)?;
    let description = sandbox::describe(file.kind, module.clone())?;
    Ok((module, description))
}

fn within_the_deadline(
    work: impl FnOnce() -> Result<Loaded, PluginFailure> + Send + 'static,
    report: impl FnOnce(Result<Loaded, PluginFailure>),
) {
    let (finished, waiting) = mpsc::channel();
    let working = thread::spawn(move || {
        let _ = finished.send(work());
    });
    match waiting.recv_timeout(DEADLINE) {
        Ok(outcome) => report(outcome),
        Err(RecvTimeoutError::Timeout) => {
            report(Err(PluginFailure::Exhausted));
            let _ = working.join();
        }
        Err(RecvTimeoutError::Disconnected) => {
            report(Err(PluginFailure::Unreadable(ABANDONED.to_owned())));
        }
    }
}

fn report(
    installation: Result<(PluginIdentifier, PluginDescription), PluginFailure>,
    file_name: String,
) -> Event {
    Event::PluginReported(match installation {
        Ok((identifier, description)) => PluginReport::Installed {
            identifier,
            description,
        },
        Err(failure) => PluginReport::Rejected(Rejection { file_name, failure }),
    })
}

fn name(part: Option<&std::ffi::OsStr>) -> String {
    part.map(|part| part.to_string_lossy().into_owned())
        .unwrap_or_default()
}
