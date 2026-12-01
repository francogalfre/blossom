use std::collections::BTreeSet;
use std::process::Command;

use serde::Deserialize;

use crate::module::{cargo, workspace};

#[derive(Debug, Default)]
pub(crate) struct Declaration {
    pub(crate) description: Option<String>,
    pub(crate) sends: BTreeSet<String>,
    pub(crate) hidden: BTreeSet<String>,
}

#[derive(Deserialize)]
struct Workspace {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    description: Option<String>,
    metadata: Option<Metadata>,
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

impl Declaration {
    pub(crate) fn of(package: &str) -> Self {
        let output = Command::new(cargo())
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .current_dir(workspace())
            .output()
            .expect("cargo could not be started");
        assert!(output.status.success(), "cargo metadata failed");
        let workspace: Workspace = serde_json::from_slice(&output.stdout)
            .expect("the metadata of the workspace could not be read");
        let package = workspace
            .packages
            .into_iter()
            .find(|candidate| candidate.name == package)
            .unwrap_or_else(|| panic!("{package} is not a package of the workspace"));
        let declared = package.metadata.and_then(|metadata| metadata.blossom);
        let (sends, hidden) = declared.map_or_else(Default::default, |declared| {
            (declared.sends, declared.hidden)
        });
        Self {
            description: package.description,
            sends,
            hidden,
        }
    }
}
