use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::module::{cargo, workspace};

const PACKAGE_FILE: &str = "package.json";
const EVERY_FOLDER: &str = "/*";
const BATTERY_COMMAND: &str = "cargo run --quiet --package blossom-harness --bin conform --";
const SCRIPT_EXTENSION: &str = "js";
const RUST: &str = "Rust";
const JAVASCRIPT: &str = "JavaScript";
const ASSEMBLYSCRIPT: &str = "AssemblyScript";

#[derive(Deserialize)]
pub(crate) struct Member {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) description: Option<String>,
    pub(crate) manifest_path: PathBuf,
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Workspace {
    packages: Vec<Member>,
}

#[derive(Deserialize)]
struct Metadata {
    blossom: Option<Declared>,
}

#[derive(Deserialize)]
struct Declared {
    #[serde(default)]
    hidden: BTreeSet<String>,
    module: Option<PathBuf>,
}

#[derive(Deserialize)]
struct Workspaces {
    workspaces: Vec<String>,
}

#[derive(Deserialize)]
struct BunPackage {
    name: String,
    #[serde(default)]
    version: String,
    description: Option<String>,
    blossom: Option<Declared>,
    #[serde(default)]
    scripts: Scripts,
}

#[derive(Default, Deserialize)]
struct Scripts {
    test: Option<String>,
}

impl Member {
    pub(crate) fn all() -> Vec<Self> {
        let output = Command::new(cargo())
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .current_dir(workspace())
            .output()
            .expect("cargo could not be started");
        assert!(output.status.success(), "cargo metadata failed");
        let workspace: Workspace = serde_json::from_slice(&output.stdout)
            .expect("the metadata of the workspace could not be read");
        workspace
            .packages
            .into_iter()
            .chain(built_by_bun())
            .collect()
    }

    pub(crate) fn named(package: &str) -> Self {
        Self::all()
            .into_iter()
            .find(|member| member.name == package)
            .unwrap_or_else(|| panic!("{package} is not a package of the workspace"))
    }

    pub(crate) fn hidden(&self) -> BTreeSet<String> {
        self.declared()
            .map(|declared| declared.hidden.clone())
            .unwrap_or_default()
    }

    pub(crate) fn module(&self) -> Option<PathBuf> {
        let module = self.declared()?.module.as_ref()?;
        let is_inside = module
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
        assert!(
            is_inside,
            "blossom.module of {} must name a file inside its package",
            self.name
        );
        Some(self.folder().join(module))
    }

    pub(crate) fn language(&self) -> &'static str {
        match self.module() {
            None => RUST,
            Some(module) if module.extension() == Some(OsStr::new(SCRIPT_EXTENSION)) => JAVASCRIPT,
            Some(_) => ASSEMBLYSCRIPT,
        }
    }

    pub(crate) fn runs_the_battery_from_its_scripts(&self) -> bool {
        read_package(&self.folder()).is_some_and(|package| {
            package
                .scripts
                .test
                .is_some_and(|test| test.ends_with(&format!("{BATTERY_COMMAND} {}", self.name)))
        })
    }

    pub(crate) fn folder(&self) -> PathBuf {
        self.manifest_path
            .parent()
            .map(PathBuf::from)
            .unwrap_or_default()
    }

    fn declared(&self) -> Option<&Declared> {
        self.metadata.as_ref()?.blossom.as_ref()
    }
}

fn built_by_bun() -> Vec<Member> {
    let root = workspace();
    let text = fs::read_to_string(root.join(PACKAGE_FILE))
        .expect("the package.json of the workspace could not be read");
    let workspaces: Workspaces =
        serde_json::from_str(&text).expect("the workspaces of package.json could not be read");
    workspaces
        .workspaces
        .iter()
        .flat_map(|pattern| folders(&root, pattern))
        .filter_map(|folder| {
            let package = read_package(&folder)?;
            package.blossom.as_ref()?.module.as_ref()?;
            Some(Member {
                name: package.name,
                version: package.version,
                description: package.description,
                manifest_path: folder.join(PACKAGE_FILE),
                metadata: Some(Metadata {
                    blossom: package.blossom,
                }),
            })
        })
        .collect()
}

fn folders(root: &Path, pattern: &str) -> Vec<PathBuf> {
    let Some(parent) = pattern.strip_suffix(EVERY_FOLDER) else {
        return vec![root.join(pattern)];
    };
    let Ok(entries) = fs::read_dir(root.join(parent)) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

fn read_package(folder: &Path) -> Option<BunPackage> {
    let text = fs::read_to_string(folder.join(PACKAGE_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}
