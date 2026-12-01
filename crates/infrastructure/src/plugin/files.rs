use std::collections::BTreeSet;
use std::fs::{self, File, Metadata};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use blossom_application::plugin::{Access, FolderName, FolderRefusal};
use blossom_protocol::plugin::{
    EntryKind, FileContent, FileRequest, FolderContent, FolderEntry, FolderRequest, Refusal,
};

const MAXIMUM_FILE_SIZE: u64 = 1024 * 1024;
const MAXIMUM_ENTRY_COUNT: usize = 4096;
const LONGEST_CUT_CHARACTER: usize = 3;
const HOME_PREFIX: &str = "~/";
const FOLDER_PREFIX: char = '@';

pub(crate) fn is_under_home(path: &str) -> bool {
    relative_to_home(path).is_some()
}

pub(super) fn read(
    request: &FileRequest,
    access: &Access,
    home: Option<&Path>,
) -> Result<FileContent, Refusal> {
    let file = granted(&request.path, access, home)?;
    let metadata = fs::metadata(&file).map_err(|_| Refusal::Failed)?;
    if !metadata.is_file() {
        return Err(Refusal::Failed);
    }
    match request.from {
        None => whole(&file, &metadata),
        Some(from) => window(&file, from),
    }
}

pub(super) fn list(
    request: &FolderRequest,
    access: &Access,
    home: Option<&Path>,
) -> Result<FolderContent, Refusal> {
    let folder = granted(&request.path, access, home)?;
    if !fs::metadata(&folder).is_ok_and(|metadata| metadata.is_dir()) {
        return Err(Refusal::Failed);
    }
    let mut entries = Vec::new();
    let mut seen = 0;
    for entry in fs::read_dir(&folder).map_err(|_| Refusal::Failed)? {
        let entry = entry.map_err(|_| Refusal::Failed)?;
        seen += 1;
        if seen > MAXIMUM_ENTRY_COUNT {
            return Err(Refusal::TooLarge);
        }
        let (Ok(name), Ok(metadata)) = (entry.file_name().into_string(), entry.metadata()) else {
            continue;
        };
        entries.push(described(name, &metadata));
    }
    entries.sort_by(|first, second| first.name.cmp(&second.name));
    Ok(FolderContent { entries })
}

pub(super) fn chosen(picked: &Path, home: Option<&Path>) -> Result<String, FolderRefusal> {
    let home = home
        .and_then(|home| fs::canonicalize(home).ok())
        .ok_or(FolderRefusal::NotAFolder)?;
    let resolved = fs::canonicalize(picked).map_err(|_| FolderRefusal::NotAFolder)?;
    if !fs::metadata(&resolved).is_ok_and(|metadata| metadata.is_dir()) {
        return Err(FolderRefusal::NotAFolder);
    }
    if resolved == home {
        return Err(FolderRefusal::WholeHome);
    }
    let relative = resolved
        .strip_prefix(&home)
        .map_err(|_| FolderRefusal::OutsideHome)?
        .to_str()
        .ok_or(FolderRefusal::NotAFolder)?;
    let path = format!("{HOME_PREFIX}{relative}");
    if is_under_home(&path) {
        Ok(path)
    } else {
        Err(FolderRefusal::NotAFolder)
    }
}

fn granted(path: &str, access: &Access, home: Option<&Path>) -> Result<PathBuf, Refusal> {
    let Some(named) = path.strip_prefix(FOLDER_PREFIX) else {
        return inside(path, &access.paths, home);
    };
    let (name, rest) = named.split_once('/').unwrap_or((named, ""));
    let folder = access
        .folders
        .get(&FolderName(name.to_owned()))
        .ok_or(Refusal::NotGranted)?;
    if !is_where_it_was_kept(folder, home) {
        return Err(Refusal::NotAllowed);
    }
    let within = match rest {
        "" => folder.clone(),
        rest => format!("{folder}/{rest}"),
    };
    inside(&within, &BTreeSet::from([folder.clone()]), home)
}

fn is_where_it_was_kept(folder: &str, home: Option<&Path>) -> bool {
    let (Some(home), Some(relative)) = (home, relative_to_home(folder)) else {
        return false;
    };
    match (
        fs::canonicalize(home.join(relative)),
        fs::canonicalize(home),
    ) {
        (Ok(resolved), Ok(home)) => resolved == home.join(relative),
        _ => false,
    }
}

fn inside(path: &str, paths: &BTreeSet<String>, home: Option<&Path>) -> Result<PathBuf, Refusal> {
    let home = home.ok_or(Refusal::Failed)?;
    let requested = home.join(relative_to_home(path).ok_or(Refusal::NotAllowed)?);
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

fn whole(file: &Path, metadata: &Metadata) -> Result<FileContent, Refusal> {
    if metadata.len() > MAXIMUM_FILE_SIZE {
        return Err(Refusal::TooLarge);
    }
    let mut bytes = Vec::new();
    File::open(file)
        .and_then(|file| file.take(MAXIMUM_FILE_SIZE + 1).read_to_end(&mut bytes))
        .map_err(|_| Refusal::Failed)?;
    if bytes.len() as u64 > MAXIMUM_FILE_SIZE {
        return Err(Refusal::TooLarge);
    }
    String::from_utf8(bytes)
        .map(|text| FileContent { text })
        .map_err(|_| Refusal::Failed)
}

fn window(file: &Path, from: u64) -> Result<FileContent, Refusal> {
    let mut opened = File::open(file).map_err(|_| Refusal::Failed)?;
    opened
        .seek(SeekFrom::Start(from))
        .map_err(|_| Refusal::Failed)?;
    let mut bytes = Vec::new();
    opened
        .take(MAXIMUM_FILE_SIZE)
        .read_to_end(&mut bytes)
        .map_err(|_| Refusal::Failed)?;
    let is_cut_at_its_end = bytes.len() as u64 == MAXIMUM_FILE_SIZE;
    let started = bytes
        .iter()
        .take(LONGEST_CUT_CHARACTER)
        .take_while(|byte| is_continuation(**byte))
        .count();
    let bytes = &bytes[started..];
    let whole_characters = match str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) if is_cut_at_its_end && error.error_len().is_none() => {
            str::from_utf8(&bytes[..error.valid_up_to()]).map_err(|_| Refusal::Failed)?
        }
        Err(_) => return Err(Refusal::Failed),
    };
    Ok(FileContent {
        text: whole_characters.to_owned(),
    })
}

fn is_continuation(byte: u8) -> bool {
    byte & 0b1100_0000 == 0b1000_0000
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
