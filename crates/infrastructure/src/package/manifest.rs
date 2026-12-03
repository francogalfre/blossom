use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

use blossom_application::configuration::AdapterCommand;
use blossom_application::package::{
    HookTemplate, PackageFile, PackageIdentifier, PackageOrigin, PackageTool, PackageVersion,
    ResolvedPackage,
};
use serde::Deserialize;

use crate::catalog::{digest, is_version};
use crate::plugin::naming::is_identifier;
use crate::plugin::text::is_plain_line;

pub(super) const RUNTIME_OPTIONS: [&str; 3] =
    ["--no-env-file", "--config=/dev/null", "--no-install"];
pub const MANIFEST: &str = "manifest.json";
const FORMAT_VERSION: u32 = 1;
pub(super) const ENTRY: &str = "main.js";
const HOOK_FOLDER: &str = "hooks";
const HOOK_EXTENSIONS: [&str; 4] = [".json", ".toml", ".yaml", ".ts"];
const MOST_HOOKS: usize = 8;
pub(super) const LARGEST_FILE: u64 = 4 << 20;
pub(super) const LARGEST_MANIFEST: u64 = 64 << 10;
const LONGEST_NAME: usize = 128;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PackageManifest {
    format_version: u32,
    identifier: String,
    version: String,
    display_name: String,
    tool: ToolDocument,
    entry: NamedFile,
    #[serde(default)]
    hooks: Vec<HookDocument>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolDocument {
    display_name: String,
    program: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NamedFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
struct HookDocument {
    #[serde(flatten)]
    file: NamedFile,
    target: String,
}

impl PackageManifest {
    pub(super) fn resolve(
        folder: &Path,
        identifier: &PackageIdentifier,
        origin: PackageOrigin,
        runtime: &Path,
    ) -> Option<ResolvedPackage> {
        let bytes = contents(folder, MANIFEST, None)?;
        let manifest: Self = serde_json::from_slice(&bytes).ok()?;
        let version = manifest.checked_version(identifier)?;
        let hooks = manifest
            .hooks
            .iter()
            .map(|hook| hook.template(folder))
            .collect::<Option<Vec<_>>>()?;
        let is_intact = manifest
            .files()
            .all(|file| file.size <= LARGEST_FILE && file.is_in(folder));
        if !is_intact {
            return None;
        }
        let entry = folder.join(&manifest.entry.path);
        let arguments = RUNTIME_OPTIONS
            .iter()
            .map(|&option| option.to_owned())
            .chain([entry.to_str()?.to_owned()])
            .collect();
        Some(ResolvedPackage {
            identifier: identifier.clone(),
            version,
            origin,
            display_name: manifest.display_name,
            tool: PackageTool {
                display_name: manifest.tool.display_name,
                program: manifest.tool.program,
            },
            digest: digest(&bytes),
            command: AdapterCommand {
                program: runtime.to_str()?.to_owned(),
                arguments,
            },
            hooks,
        })
    }

    fn checked_version(&self, identifier: &PackageIdentifier) -> Option<PackageVersion> {
        let is_well_formed = self.format_version == FORMAT_VERSION
            && self.identifier == identifier.0
            && is_identifier(&self.identifier)
            && is_plain_line(&self.display_name, LONGEST_NAME)
            && is_plain_line(&self.tool.display_name, LONGEST_NAME)
            && is_plain_line(&self.tool.program, LONGEST_NAME)
            && self.entry.path == ENTRY
            && self.hooks.len() <= MOST_HOOKS;
        if !is_well_formed || !is_version(&self.version) {
            return None;
        }
        let mut numbers = self.version.split('.').map(str::parse);
        Some(PackageVersion {
            major: numbers.next()?.ok()?,
            minor: numbers.next()?.ok()?,
            patch: numbers.next()?.ok()?,
        })
    }

    fn files(&self) -> impl Iterator<Item = &NamedFile> {
        std::iter::once(&self.entry).chain(self.hooks.iter().map(|hook| &hook.file))
    }
}

impl NamedFile {
    fn is_in(&self, folder: &Path) -> bool {
        contents(folder, &self.path, Some(self.size))
            .is_some_and(|bytes| digest(&bytes) == self.sha256)
    }
}

impl HookDocument {
    fn template(&self, folder: &Path) -> Option<HookTemplate> {
        let file = self
            .file
            .path
            .strip_prefix(HOOK_FOLDER)?
            .strip_prefix('/')?;
        let name = HOOK_EXTENSIONS
            .iter()
            .find_map(|extension| file.strip_suffix(extension))?;
        let is_one_word = !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
        let target = PathBuf::from(&self.target);
        let is_inside_home = target.components().count() > 0
            && target
                .components()
                .all(|component| matches!(component, Component::Normal(_)));
        (is_one_word && is_inside_home && is_plain_line(&self.target, LONGEST_NAME)).then(|| {
            HookTemplate {
                path: folder.join(&self.file.path),
                target,
                digest: self.file.sha256.clone(),
            }
        })
    }
}

pub fn named_files(bytes: &[u8]) -> Option<Vec<NamedFile>> {
    let fits = u64::try_from(bytes.len()).is_ok_and(|size| size <= LARGEST_MANIFEST);
    let manifest: PackageManifest = serde_json::from_slice(bytes).ok().filter(|_| fits)?;
    let identifier = PackageIdentifier(manifest.identifier.clone());
    manifest.checked_version(&identifier)?;
    let are_hooks_named_well = manifest
        .hooks
        .iter()
        .all(|hook| hook.template(Path::new("")).is_some());
    let files: Vec<NamedFile> = manifest.files().cloned().collect();
    let mut paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    let is_each_named_once = paths.len() == files.len();
    let are_sizes_possible = files.iter().all(|file| file.size <= LARGEST_FILE);
    (are_hooks_named_well && is_each_named_once && are_sizes_possible).then_some(files)
}

pub fn packaged(
    folder: &Path,
    identifier: &PackageIdentifier,
) -> Option<(ResolvedPackage, Vec<PackageFile>)> {
    let package =
        PackageManifest::resolve(folder, identifier, PackageOrigin::Catalog, Path::new("bun"))?;
    let manifest = contents(folder, MANIFEST, None)?;
    let mut files = vec![PackageFile {
        path: MANIFEST.to_owned(),
        content: manifest.clone(),
    }];
    for file in named_files(&manifest)? {
        files.push(PackageFile {
            content: contents(folder, &file.path, Some(file.size))?,
            path: file.path,
        });
    }
    Some((package, files))
}

fn contents(folder: &Path, path: &str, size: Option<u64>) -> Option<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(folder.join(path))
        .ok()?;
    let length = file
        .metadata()
        .ok()
        .filter(|metadata| metadata.is_file())?
        .len();
    let fits = size.map_or(length <= LARGEST_MANIFEST, |size| length == size);
    if !fits {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(length).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}
