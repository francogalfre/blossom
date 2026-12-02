mod kept;
#[cfg(test)]
mod tests;

pub use kept::{KeptEntry, KeptReason};

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::connection::{HooksRemoval, blossom_hooks, take_out_blossom_hooks};

const DATA_FOLDERS: &str = "Library/Application Support";
const SHARED_FOLDER: &str = "Blossom";
const BACKUPS: &str = "backups";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uninstallation {
    pub folder: PathBuf,
    pub hooks: Vec<HooksRemoval>,
    pub removed: Vec<PathBuf>,
    pub kept: Vec<KeptEntry>,
    home: PathBuf,
}

impl Uninstallation {
    pub fn plan(home: &Path, folder: &Path, removes_backups: bool) -> Option<Self> {
        let data_folders = home.join(DATA_FOLDERS);
        let name = folder.file_name()?;
        if folder.parent() != Some(data_folders.as_path()) || folder != data_folders.join(name) {
            return None;
        }
        let shared = data_folders.join(SHARED_FOLDER);
        let owns_the_shared_folder = folder == shared;
        let hooks = if owns_the_shared_folder {
            blossom_hooks(home)
        } else {
            Vec::new()
        };
        let mut kept = Vec::new();
        let mut removed = Vec::new();
        if !owns_the_shared_folder {
            kept.extend(blossom_hooks(home).into_iter().map(|removal| KeptEntry {
                path: removal.path,
                reason: KeptReason::Shared,
            }));
            if fs::symlink_metadata(&shared).is_ok() {
                kept.push(KeptEntry {
                    path: shared,
                    reason: KeptReason::Shared,
                });
            }
        }
        let backups = folder.join(BACKUPS);
        let keeps_backups = owns_the_shared_folder
            && !removes_backups
            && (fs::symlink_metadata(&backups).is_ok()
                || hooks.iter().any(|removal| removal.fault.is_none()));
        let metadata = fs::symlink_metadata(folder);
        if metadata
            .as_ref()
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            kept.push(KeptEntry {
                path: folder.to_path_buf(),
                reason: KeptReason::Link,
            });
        } else {
            if metadata.is_ok_and(|metadata| metadata.is_dir()) {
                removed = fs::read_dir(folder)
                    .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
                    .unwrap_or_default();
            }
            if owns_the_shared_folder && removes_backups && !removed.contains(&backups) {
                removed.push(backups.clone());
            }
            removed.retain(|entry| !(keeps_backups && entry == &backups));
            removed.sort();
        }
        if keeps_backups {
            kept.push(KeptEntry {
                path: backups,
                reason: KeptReason::Backups,
            });
        }
        Some(Self {
            folder: folder.to_path_buf(),
            hooks,
            removed,
            kept,
            home: home.to_path_buf(),
        })
    }

    pub fn carry_out(&self) -> Vec<PathBuf> {
        let mut unremoved = Vec::new();
        for removal in &self.hooks {
            if removal.fault.is_none()
                && take_out_blossom_hooks(&self.home, removal.adapter).is_err()
            {
                unremoved.push(removal.path.clone());
            }
        }
        for path in &self.removed {
            if remove(path).is_err() {
                unremoved.push(path.clone());
            }
        }
        let is_an_empty_folder = fs::symlink_metadata(&self.folder)
            .is_ok_and(|metadata| metadata.is_dir())
            && fs::read_dir(&self.folder).is_ok_and(|mut entries| entries.next().is_none());
        if is_an_empty_folder && fs::remove_dir(&self.folder).is_err() {
            unremoved.push(self.folder.clone());
        }
        unremoved
    }
}

fn remove(path: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}
