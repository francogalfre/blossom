use std::fs;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use blossom_application::package::{PackageOrigin, ResolvedPackage};
use blossom_protocol::catalog::MAXIMUM_MANIFEST_SIZE;

use super::manifest::{MANIFEST, Manifest};
use crate::catalog::digest;

pub(crate) fn read(
    folder: &Path,
    origin: PackageOrigin,
    engine: &Path,
) -> Result<ResolvedPackage, String> {
    if !is_a_real(folder, |kind| kind.is_dir()) {
        return Err("it is not a folder".to_owned());
    }
    let bytes = regular_file(&folder.join(MANIFEST), MAXIMUM_MANIFEST_SIZE)?;
    let manifest = Manifest::checked(&bytes)?;
    let is_named_after_its_folder = folder
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == manifest.identifier.0);
    if !is_named_after_its_folder {
        return Err("its identifier is not the name of its folder".to_owned());
    }
    for file in &manifest.files {
        let content = regular_file(&folder.join(&file.path), file.size)?;
        let is_the_one_named =
            u64::try_from(content.len()).ok() == Some(file.size) && digest(&content) == file.sha256;
        if !is_the_one_named {
            return Err(format!("{} is not the file its manifest names", file.path));
        }
    }
    Ok(manifest.resolved(folder, origin, digest(&bytes), engine))
}

fn regular_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let is_inside_a_real_folder = path
        .parent()
        .is_some_and(|parent| is_a_real(parent, |kind| kind.is_dir()));
    if !is_inside_a_real_folder || !is_a_real(path, |kind| kind.is_file()) {
        return Err(format!("{name} is not a regular file"));
    }
    let mut content = Vec::new();
    fs::File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut content))
        .map_err(|error| format!("{name}: {error}"))?;
    match u64::try_from(content.len()).is_ok_and(|size| size <= limit) {
        true => Ok(content),
        false => Err(format!("{name} is larger than its manifest says")),
    }
}

fn is_a_real(path: &Path, is_kind: impl Fn(&fs::FileType) -> bool) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| is_kind(&metadata.file_type()))
}
