use std::path::{Path, PathBuf};

use blossom_application::configuration::AdapterCommand;
use blossom_application::package::{
    HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageVersion, ResolvedPackage,
};
use blossom_protocol::catalog::{
    MAXIMUM_HOOK_COUNT, MAXIMUM_MANIFEST_SIZE, MAXIMUM_PACKAGE_FILE_SIZE,
};
use blossom_protocol::plugin::MAXIMUM_TEXT_LENGTH;
use serde::Deserialize;

use crate::catalog::{is_digest, is_program, is_target, is_version};
use crate::plugin::naming::is_identifier;
use crate::plugin::text::{flattened, is_plain_line};

pub const MANIFEST: &str = "manifest.json";
pub(crate) const ENTRY: &str = "main.js";
const FORMAT_VERSION: u32 = 1;
const HOOKS: &str = "hooks";
const HOOK_EXTENSION: &str = ".json";
const ENGINE_OPTIONS: [&str; 3] = ["--no-env-file", "--config=/dev/null", "--no-install"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub(crate) identifier: PackageIdentifier,
    pub(crate) version: PackageVersion,
    display_name: String,
    tool: PackageTool,
    pub(crate) files: Vec<NamedFile>,
    hooks: Vec<(String, PathBuf, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NamedFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    format_version: u32,
    identifier: String,
    version: String,
    display_name: String,
    tool: ToolDocument,
    entry: NamedFile,
    hooks: Vec<HookDocument>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolDocument {
    display_name: String,
    program: String,
}

#[derive(Deserialize)]
struct HookDocument {
    path: String,
    size: u64,
    sha256: String,
    target: String,
}

impl Manifest {
    pub(crate) fn checked(bytes: &[u8]) -> Result<Self, String> {
        if u64::try_from(bytes.len()).map_or(true, |size| size > MAXIMUM_MANIFEST_SIZE) {
            return Err(format!(
                "its manifest is larger than {MAXIMUM_MANIFEST_SIZE} bytes"
            ));
        }
        let document: Document = serde_json::from_slice(bytes).map_err(|error| {
            flattened(
                &format!("its manifest cannot be read: {error}"),
                MAXIMUM_TEXT_LENGTH,
            )
        })?;
        checked(document)
    }

    pub(crate) fn resolved(
        &self,
        folder: &Path,
        origin: PackageOrigin,
        digest: String,
        engine: &Path,
    ) -> ResolvedPackage {
        ResolvedPackage {
            identifier: self.identifier.clone(),
            version: self.version,
            origin,
            display_name: self.display_name.clone(),
            tool: self.tool.clone(),
            digest,
            command: AdapterCommand {
                program: engine.display().to_string(),
                arguments: ENGINE_OPTIONS
                    .iter()
                    .map(|option| (*option).to_owned())
                    .chain(std::iter::once(folder.join(ENTRY).display().to_string()))
                    .collect(),
            },
            hooks: self
                .hooks
                .iter()
                .map(|(path, target, digest)| HookTemplate {
                    path: folder.join(path),
                    target: target.clone(),
                    digest: digest.clone(),
                })
                .collect(),
        }
    }
}

pub fn named_files(bytes: &[u8]) -> Result<Vec<NamedFile>, String> {
    Manifest::checked(bytes).map(|manifest| manifest.files)
}

pub(crate) fn is_hook_path(path: &str) -> bool {
    path.strip_prefix(HOOKS)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|name| name.strip_suffix(HOOK_EXTENSION))
        .is_some_and(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()))
}

fn checked(document: Document) -> Result<Manifest, String> {
    if document.format_version != FORMAT_VERSION {
        return Err(format!(
            "its manifest is format {}, which this Blossom does not read",
            document.format_version
        ));
    }
    if !is_identifier(&document.identifier) {
        return Err("its identifier is not lowercase words joined by hyphens".to_owned());
    }
    let version = Some(&document.version)
        .filter(|version| is_version(version))
        .and_then(|version| PackageVersion::parsed(version))
        .ok_or_else(|| "its version is not three whole numbers".to_owned())?;
    let are_names_plain = is_plain_line(&document.display_name, MAXIMUM_TEXT_LENGTH)
        && is_plain_line(&document.tool.display_name, MAXIMUM_TEXT_LENGTH);
    if !are_names_plain || !is_program(&document.tool.program) {
        return Err("its name or its tool is not one plain line".to_owned());
    }
    if document.entry.path != ENTRY {
        return Err(format!("its entry is not {ENTRY}"));
    }
    if document.hooks.len() > MAXIMUM_HOOK_COUNT {
        return Err(format!(
            "it brings more than {MAXIMUM_HOOK_COUNT} templates of hooks"
        ));
    }
    for (index, hook) in document.hooks.iter().enumerate() {
        let is_repeated = document.hooks[..index]
            .iter()
            .any(|known| known.path == hook.path || known.target == hook.target);
        if !is_hook_path(&hook.path) || !is_target(&hook.target) || is_repeated {
            return Err(format!(
                "it names a template of hooks `{}` for `{}` that it may not",
                flattened(&hook.path, MAXIMUM_TEXT_LENGTH),
                flattened(&hook.target, MAXIMUM_TEXT_LENGTH)
            ));
        }
    }
    let files: Vec<NamedFile> = std::iter::once(document.entry)
        .chain(document.hooks.iter().map(|hook| NamedFile {
            path: hook.path.clone(),
            size: hook.size,
            sha256: hook.sha256.clone(),
        }))
        .collect();
    if let Some(file) = files
        .iter()
        .find(|file| file.size > MAXIMUM_PACKAGE_FILE_SIZE || !is_digest(&file.sha256))
    {
        return Err(format!(
            "it names `{}` with a size or a sha256 a package cannot have",
            flattened(&file.path, MAXIMUM_TEXT_LENGTH)
        ));
    }
    Ok(Manifest {
        identifier: PackageIdentifier(document.identifier),
        version,
        display_name: document.display_name,
        tool: PackageTool {
            display_name: document.tool.display_name,
            program: document.tool.program,
        },
        files,
        hooks: document
            .hooks
            .into_iter()
            .map(|hook| (hook.path, PathBuf::from(hook.target), hook.sha256))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_of_hooks_is_one_lowercase_word_in_the_folder_of_hooks() {
        for path in ["hooks/settings.json", "hooks/hooks.json"] {
            assert!(is_hook_path(path), "{path:?}");
        }
        for path in [
            "settings.json",
            "hooks/../manifest.json",
            "hooks/../../.ssh/config.json",
            "/hooks/settings.json",
            "hooks/sub/settings.json",
            "hooks/Settings.json",
            "hooks/.json",
            "hooks/settings.js",
            "hooks\\settings.json",
        ] {
            assert!(!is_hook_path(path), "{path:?}");
        }
    }
}
