use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use blossom_application::connection::HooksFault;

use super::backup::Backups;

const LARGEST_FILE: u64 = 8 * 1024 * 1024;
const OWNER_WRITES: u32 = 0o200;
const CREATED_MODE: u32 = 0o600;
const CREATED_FOLDER_MODE: u32 = 0o700;

pub(super) enum Contents {
    Missing,
    Present {
        real: PathBuf,
        text: String,
        mode: u32,
    },
}

impl Contents {
    pub(super) fn text(&self) -> &str {
        match self {
            Self::Missing => "",
            Self::Present { text, .. } => text,
        }
    }
}

pub(super) fn read(path: &Path) -> Result<Contents, HooksFault> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Contents::Missing),
        Err(_) => return Err(HooksFault::Unreadable),
    };
    let real = if metadata.file_type().is_symlink() {
        fs::canonicalize(path).map_err(|_| HooksFault::NotAFile)?
    } else {
        path.to_path_buf()
    };
    let metadata = fs::metadata(&real).map_err(|_| HooksFault::Unreadable)?;
    if !metadata.is_file() {
        return Err(HooksFault::NotAFile);
    }
    if metadata.uid() != current_user() {
        return Err(HooksFault::NotYours);
    }
    if metadata.len() > LARGEST_FILE {
        return Err(HooksFault::TooLarge);
    }
    let bytes = fs::read(&real).map_err(|_| HooksFault::Unreadable)?;
    let text = String::from_utf8(bytes).map_err(|_| HooksFault::NotJson)?;
    Ok(Contents::Present {
        real,
        text,
        mode: metadata.mode() & 0o7777,
    })
}

pub(super) fn write(
    path: &Path,
    contents: &Contents,
    text: &str,
    backups: &Backups,
) -> Result<(), HooksFault> {
    match contents {
        Contents::Present {
            real,
            text: original,
            mode,
        } => {
            if mode & OWNER_WRITES == 0 {
                return Err(HooksFault::ReadOnly);
            }
            backups
                .keep(original.as_bytes())
                .map_err(|_| HooksFault::NotWritten)?;
            replace(real, *mode, text, || {
                fs::read(real).is_ok_and(|current| current == original.as_bytes())
            })
        }
        Contents::Missing => {
            let folder = path.parent().ok_or(HooksFault::NotWritten)?;
            DirBuilder::new()
                .recursive(true)
                .mode(CREATED_FOLDER_MODE)
                .create(folder)
                .map_err(|_| HooksFault::NotWritten)?;
            replace(path, CREATED_MODE, text, || {
                fs::symlink_metadata(path).is_err_and(|error| error.kind() == ErrorKind::NotFound)
            })
        }
    }
}

fn replace(
    destination: &Path,
    mode: u32,
    text: &str,
    is_unchanged: impl Fn() -> bool,
) -> Result<(), HooksFault> {
    let folder = destination.parent().ok_or(HooksFault::NotWritten)?;
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(HooksFault::NotWritten)?;
    let temporary = folder.join(format!(".{name}.blossom-{}", std::process::id()));
    let written = (|| {
        let mut file: File = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&temporary)?;
        file.set_permissions(Permissions::from_mode(mode))?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
        return Err(HooksFault::NotWritten);
    }
    if !is_unchanged() {
        let _ = fs::remove_file(&temporary);
        return Err(HooksFault::ChangedMeanwhile);
    }
    if fs::rename(&temporary, destination).is_err() {
        let _ = fs::remove_file(&temporary);
        return Err(HooksFault::NotWritten);
    }
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
    Ok(())
}

fn current_user() -> u32 {
    unsafe { libc::getuid() }
}
