use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use blossom_application::catalog::CatalogAdapter;
use blossom_application::event::Event;
use blossom_application::package::{
    PackageFile, PackageIdentifier, PackageListing, PackageOrigin, PackageReport, PackageTask,
    ResolvedPackage, Trial,
};
use blossom_application::ports::{AdapterPackages, EventSink, PackageInstaller};
use blossom_protocol::catalog::{
    MAXIMUM_HOOK_COUNT, MAXIMUM_MANIFEST_SIZE, MAXIMUM_PACKAGE_FILE_SIZE,
};

use super::folder::read;
use super::manifest::{ENTRY, MANIFEST, Manifest, is_hook_path};
use crate::plugin::naming::is_identifier;
use crate::plugin::text::{MAXIMUM_DETAIL_LENGTH, flattened};

const ADAPTERS: &str = "adapters";
const STAGING: &str = "staging";
const PREVIOUS: &str = "previous";
const HOOKS: &str = "hooks";

pub struct FolderPackages {
    included: PathBuf,
    support: PathBuf,
    engine: PathBuf,
    sink: Mutex<Option<EventSink>>,
    working: Arc<Mutex<()>>,
}

impl FolderPackages {
    pub fn new(included: PathBuf, support: PathBuf, engine: PathBuf) -> Self {
        Self {
            included,
            support,
            engine,
            sink: Mutex::new(None),
            working: Arc::new(Mutex::new(())),
        }
    }

    fn folders(&self) -> Folders {
        Folders {
            included: self.included.clone(),
            installed: self.support.join(ADAPTERS),
            staging: self.support.join(STAGING),
            previous: self.support.join(PREVIOUS),
            engine: self.engine.clone(),
        }
    }
}

impl AdapterPackages for FolderPackages {
    fn resolve(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
        self.folders().resolve(identifier)
    }
}

impl PackageInstaller for FolderPackages {
    fn start(&self, sink: EventSink) {
        let folders = self.folders();
        let listing = {
            let _working = self.working.lock().unwrap_or_else(PoisonError::into_inner);
            folders.recover();
            folders.listing()
        };
        *self.sink.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&sink));
        sink(vec![Event::PackageReported(PackageReport::Listed(listing))]);
    }

    fn perform(&self, task: PackageTask) {
        let sink = self
            .sink
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(sink) = sink else {
            return;
        };
        let folders = self.folders();
        let working = Arc::clone(&self.working);
        thread::spawn(move || {
            let _working = working.lock().unwrap_or_else(PoisonError::into_inner);
            let report = match task {
                PackageTask::Install { adapter, files } => PackageReport::Installed {
                    identifier: adapter.identifier.clone(),
                    outcome: folders
                        .install(&adapter, &files)
                        .map(|()| folders.listing())
                        .map_err(|detail| flattened(&detail, MAXIMUM_DETAIL_LENGTH)),
                },
                PackageTask::Keep(identifier) => {
                    folders.keep(&identifier);
                    return;
                }
                PackageTask::Restore {
                    identifier,
                    revoked,
                } => {
                    folders.restore(&identifier, &revoked);
                    PackageReport::Restored {
                        identifier,
                        listing: folders.listing(),
                    }
                }
            };
            sink(vec![Event::PackageReported(report)]);
        });
    }
}

struct Folders {
    included: PathBuf,
    installed: PathBuf,
    staging: PathBuf,
    previous: PathBuf,
    engine: PathBuf,
}

impl Folders {
    fn resolve(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
        let included = self.read(&self.included, identifier, PackageOrigin::Included);
        let installed = self.read(&self.installed, identifier, PackageOrigin::Catalog);
        match (included, installed) {
            (Some(included), Some(installed)) if installed.version > included.version => {
                Some(installed)
            }
            (Some(included), _) => Some(included),
            (None, installed) => installed,
        }
    }

    fn listing(&self) -> PackageListing {
        let identifiers: BTreeSet<PackageIdentifier> = [&self.included, &self.installed]
            .into_iter()
            .flat_map(|folder| identifiers_in(folder))
            .collect();
        let packages: Vec<ResolvedPackage> = identifiers
            .iter()
            .filter_map(|identifier| self.resolve(identifier))
            .collect();
        let trials = identifiers_in(&self.previous)
            .into_iter()
            .filter_map(|identifier| {
                let tried = self.read(&self.installed, &identifier, PackageOrigin::Catalog)?;
                Some(Trial::between(&tried, self.before(&identifier).as_ref()))
            })
            .collect();
        PackageListing { packages, trials }
    }

    fn install(&self, adapter: &CatalogAdapter, files: &[PackageFile]) -> Result<(), String> {
        let name = &adapter.identifier.0;
        if !is_identifier(name) {
            return Err("its identifier cannot name a folder".to_owned());
        }
        if exists(&self.previous.join(name)) {
            return Err("a version of it is still being tried".to_owned());
        }
        if let Some(installed) = self.resolve(&adapter.identifier)
            && installed.version >= adapter.version
        {
            return Err(format!(
                "version {} is installed, and an adapter never goes back to {}",
                installed.version, adapter.version
            ));
        }
        let staging = self.staging.join(name);
        remove(&staging).map_err(said)?;
        let written = write_all(&staging, files).and_then(|()| {
            let staged = read(&staging, PackageOrigin::Catalog, &self.engine)?;
            adapter.admits(&staged)
        });
        if let Err(problem) = written {
            let _ = remove(&staging);
            return Err(problem);
        }
        self.swap(name, &staging).map_err(|error| {
            let _ = remove(&staging);
            said(error)
        })
    }

    fn swap(&self, name: &str, staging: &Path) -> io::Result<()> {
        let installed = self.installed.join(name);
        let previous = self.previous.join(name);
        fs::create_dir_all(&self.installed)?;
        fs::create_dir_all(&self.previous)?;
        match exists(&installed) {
            true => fs::rename(&installed, &previous)?,
            false => fs::create_dir(&previous)?,
        }
        fs::rename(staging, &installed).inspect_err(|_| {
            self.restore(&PackageIdentifier(name.to_owned()), &[]);
        })
    }

    fn keep(&self, identifier: &PackageIdentifier) {
        if is_identifier(&identifier.0) {
            let _ = remove(&self.previous.join(&identifier.0));
        }
    }

    fn restore(&self, identifier: &PackageIdentifier, revoked: &[String]) {
        let name = &identifier.0;
        if !is_identifier(name) {
            return;
        }
        let previous = self.previous.join(name);
        if !exists(&previous) {
            return;
        }
        let installed = self.installed.join(name);
        let _ = remove(&installed);
        let is_revoked = self
            .read(&self.previous, identifier, PackageOrigin::Catalog)
            .is_some_and(|package| revoked.contains(&package.digest));
        match exists(&previous.join(MANIFEST)) && !is_revoked {
            true => {
                let _ = fs::create_dir_all(&self.installed)
                    .and_then(|()| fs::rename(&previous, &installed));
            }
            false => {
                let _ = remove(&previous);
            }
        }
    }

    fn recover(&self) {
        let _ = remove(&self.staging);
        for identifier in identifiers_in(&self.previous) {
            if !exists(&self.installed.join(&identifier.0)) {
                self.restore(&identifier, &[]);
            }
        }
    }

    fn before(&self, identifier: &PackageIdentifier) -> Option<ResolvedPackage> {
        self.read(&self.previous, identifier, PackageOrigin::Catalog)
            .or_else(|| self.read(&self.included, identifier, PackageOrigin::Included))
    }

    fn read(
        &self,
        folder: &Path,
        identifier: &PackageIdentifier,
        origin: PackageOrigin,
    ) -> Option<ResolvedPackage> {
        (is_identifier(&identifier.0) && folder.is_absolute() && self.engine.is_absolute())
            .then(|| read(&folder.join(&identifier.0), origin, &self.engine).ok())
            .flatten()
    }
}

fn write_all(folder: &Path, files: &[PackageFile]) -> Result<(), String> {
    let manifest = files
        .iter()
        .find(|file| file.path == MANIFEST)
        .ok_or_else(|| "it has no manifest".to_owned())
        .and_then(|file| Manifest::checked(&file.content))?;
    let named: BTreeSet<&str> = std::iter::once(MANIFEST)
        .chain(manifest.files.iter().map(|file| file.path.as_str()))
        .collect();
    let given: BTreeSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    if files.len() > 2 + MAXIMUM_HOOK_COUNT || given.len() != files.len() || given != named {
        return Err("its files are not its manifest and the files it names".to_owned());
    }
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent).map_err(said)?;
    }
    fs::create_dir(folder).map_err(said)?;
    for file in files {
        let limit = match file.path.as_str() {
            MANIFEST => MAXIMUM_MANIFEST_SIZE,
            ENTRY => MAXIMUM_PACKAGE_FILE_SIZE,
            path if is_hook_path(path) => MAXIMUM_PACKAGE_FILE_SIZE,
            path => {
                return Err(format!(
                    "it names a file `{}` outside what a package holds",
                    flattened(path, MAXIMUM_DETAIL_LENGTH)
                ));
            }
        };
        if u64::try_from(file.content.len()).map_or(true, |size| size > limit) {
            return Err(format!("{} is larger than a package holds", file.path));
        }
        if is_hook_path(&file.path) && !exists(&folder.join(HOOKS)) {
            fs::create_dir(folder.join(HOOKS)).map_err(said)?;
        }
        write_new(&folder.join(&file.path), &file.content).map_err(said)?;
    }
    Ok(())
}

fn write_new(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    file.write_all(content)?;
    file.sync_all()
}

fn identifiers_in(folder: &Path) -> Vec<PackageIdentifier> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut identifiers: Vec<PackageIdentifier> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .filter(|name| is_identifier(name))
        .map(PackageIdentifier)
        .collect();
    identifiers.sort();
    identifiers
}

fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn remove(path: &Path) -> io::Result<()> {
    let removed = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) => Err(error),
    };
    match removed {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

fn said(error: io::Error) -> String {
    error.to_string()
}
