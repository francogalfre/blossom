use std::collections::BTreeSet;
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use blossom_protocol::plugin::{
    EntryKind, FileContent, FileRequest, FolderContent, FolderEntry, Refusal,
};

const MAXIMUM_FILE_SIZE: u64 = 1024 * 1024;
const MAXIMUM_ENTRY_COUNT: usize = 4096;
const HOME_PREFIX: &str = "~/";

pub(super) fn is_under_home(path: &str) -> bool {
    relative_to_home(path).is_some()
}

pub(super) fn read(
    request: &FileRequest,
    paths: &BTreeSet<String>,
    home: Option<&Path>,
) -> Result<FileContent, Refusal> {
    let file = granted(request, paths, home)?;
    let metadata = fs::metadata(&file).map_err(|_| Refusal::Failed)?;
    if !metadata.is_file() {
        return Err(Refusal::Failed);
    }
    if metadata.len() > MAXIMUM_FILE_SIZE {
        return Err(Refusal::TooLarge);
    }
    let mut bytes = Vec::new();
    File::open(&file)
        .and_then(|file| file.take(MAXIMUM_FILE_SIZE + 1).read_to_end(&mut bytes))
        .map_err(|_| Refusal::Failed)?;
    if bytes.len() as u64 > MAXIMUM_FILE_SIZE {
        return Err(Refusal::TooLarge);
    }
    String::from_utf8(bytes)
        .map(|text| FileContent { text })
        .map_err(|_| Refusal::Failed)
}

pub(super) fn list(
    request: &FileRequest,
    paths: &BTreeSet<String>,
    home: Option<&Path>,
) -> Result<FolderContent, Refusal> {
    let folder = granted(request, paths, home)?;
    if !fs::metadata(&folder).is_ok_and(|metadata| metadata.is_dir()) {
        return Err(Refusal::Failed);
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&folder).map_err(|_| Refusal::Failed)? {
        let entry = entry.map_err(|_| Refusal::Failed)?;
        if entries.len() == MAXIMUM_ENTRY_COUNT {
            return Err(Refusal::TooLarge);
        }
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let metadata = entry.metadata().map_err(|_| Refusal::Failed)?;
        entries.push(described(name, &metadata));
    }
    entries.sort_by(|first, second| first.name.cmp(&second.name));
    Ok(FolderContent { entries })
}

fn granted(
    request: &FileRequest,
    paths: &BTreeSet<String>,
    home: Option<&Path>,
) -> Result<PathBuf, Refusal> {
    let home = home.ok_or(Refusal::Failed)?;
    let requested = home.join(relative_to_home(&request.path).ok_or(Refusal::NotAllowed)?);
    let granted: Vec<PathBuf> = paths
        .iter()
        .filter_map(|path| relative_to_home(path))
        .map(|path| home.join(path))
        .filter(|granted| requested.starts_with(granted))
        .collect();
    if granted.is_empty() {
        return Err(Refusal::NotAllowed);
    }

    let resolved = fs::canonicalize(&requested).map_err(|_| Refusal::NotAllowed)?;
    let is_inside_what_was_granted = granted
        .iter()
        .filter_map(|granted| fs::canonicalize(granted).ok())
        .any(|granted| resolved.starts_with(granted));
    if is_inside_what_was_granted {
        Ok(resolved)
    } else {
        Err(Refusal::NotAllowed)
    }
}

fn described(name: String, metadata: &Metadata) -> FolderEntry {
    let kind = if metadata.is_file() {
        EntryKind::File
    } else if metadata.is_dir() {
        EntryKind::Folder
    } else {
        EntryKind::Other
    };
    let modified_seconds = metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());
    FolderEntry {
        name,
        kind,
        size: if kind == EntryKind::File {
            metadata.len()
        } else {
            0
        },
        modified_seconds,
    }
}

fn relative_to_home(path: &str) -> Option<&Path> {
    let relative = Path::new(path.strip_prefix(HOME_PREFIX)?);
    let has_only_names = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    let names_something = relative.components().next().is_some();
    (has_only_names && names_something).then_some(relative)
}
