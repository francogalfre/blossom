use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

use crate::module::{cargo, workspace};

#[derive(Deserialize)]
pub(crate) struct Member {
    pub(crate) name: String,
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
    sends: BTreeSet<String>,
    #[serde(default)]
    hidden: BTreeSet<String>,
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
        workspace.packages
    }

    pub(crate) fn named(package: &str) -> Self {
        Self::all()
            .into_iter()
            .find(|member| member.name == package)
            .unwrap_or_else(|| panic!("{package} is not a package of the workspace"))
    }

    pub(crate) fn sends(&self) -> BTreeSet<String> {
        self.declared()
            .map(|declared| declared.sends.clone())
            .unwrap_or_default()
    }

    pub(crate) fn hidden(&self) -> BTreeSet<String> {
        self.declared()
            .map(|declared| declared.hidden.clone())
            .unwrap_or_default()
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
