use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use blossom_protocol::plugin::{FileContent, FileRequest, Refusal};

const MAXIMUM_FILE_SIZE: u64 = 1024 * 1024;
const HOME_PREFIX: &str = "~/";

pub(super) fn is_under_home(path: &str) -> bool {
    relative_to_home(path).is_some()
}

pub(super) fn read(
    request: &FileRequest,
    paths: &BTreeSet<String>,
    home: Option<&Path>,
) -> Result<FileContent, Refusal> {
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

    let file = fs::canonicalize(&requested).map_err(|_| Refusal::NotAllowed)?;
    let is_inside_what_was_granted = granted
        .iter()
        .filter_map(|granted| fs::canonicalize(granted).ok())
        .any(|granted| file.starts_with(granted));
    if !is_inside_what_was_granted {
        return Err(Refusal::NotAllowed);
    }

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

fn relative_to_home(path: &str) -> Option<&Path> {
    let relative = Path::new(path.strip_prefix(HOME_PREFIX)?);
    let has_only_names = relative
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    let names_something = relative.components().next().is_some();
    (has_only_names && names_something).then_some(relative)
}
