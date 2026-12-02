use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

use blossom_application::configuration::AdapterCommand;
use blossom_application::package::{
    HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageVersion, ResolvedPackage,
};
use serde::Deserialize;

use crate::catalog::{digest, is_version};
use crate::plugin::naming::is_identifier;
use crate::plugin::text::is_plain_line;

pub(super) const RUNTIME_OPTIONS: [&str; 3] =
    ["--no-env-file", "--config=/dev/null", "--no-install"];
const MANIFEST: &str = "manifest.json";
const FORMAT_VERSION: u32 = 1;
const ENTRY: &str = "main.js";
const HOOK_FOLDER: &str = "hooks";
const HOOK_EXTENSION: &str = ".json";
const MOST_HOOKS: usize = 8;
const LARGEST_FILE: u64 = 4 << 20;
const LARGEST_MANIFEST: u64 = 64 << 10;
const LONGEST_NAME: usize = 128;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PackageManifest {
    format_version: u32,
    identifier: String,
    version: String,
    display_name: String,
    tool: ToolDocument,
    entry: FileDocument,
    #[serde(default)]
    hooks: Vec<HookDocument>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolDocument {
    display_name: String,
    program: String,
}

#[derive(Deserialize)]
struct FileDocument {
    path: String,
    size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct HookDocument {
    #[serde(flatten)]
    file: FileDocument,
    target: String,
}

impl PackageManifest {
    pub(super) fn resolve(
        folder: &Path,
        identifier: &PackageIdentifier,
        origin: PackageOrigin,
        runtime: &Path,
    ) -> Option<ResolvedPackage> {
        let manifest: Self = serde_json::from_slice(&contents(folder, MANIFEST, None)?).ok()?;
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

    fn files(&self) -> impl Iterator<Item = &FileDocument> {
        std::iter::once(&self.entry).chain(self.hooks.iter().map(|hook| &hook.file))
    }
}

impl FileDocument {
    fn is_in(&self, folder: &Path) -> bool {
        contents(folder, &self.path, Some(self.size))
            .is_some_and(|bytes| digest(&bytes) == self.sha256)
    }
}

impl HookDocument {
    fn template(&self, folder: &Path) -> Option<HookTemplate> {
        let name = self
            .file
            .path
            .strip_prefix(HOOK_FOLDER)?
            .strip_prefix('/')?
            .strip_suffix(HOOK_EXTENSION)?;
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
            }
        })
    }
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
