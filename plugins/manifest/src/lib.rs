#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod kind;
mod project;
mod toml;

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, FilesPermission, Indicator, MAXIMUM_INDICATOR_LENGTH,
    Permissions, Plugin, PluginManifest, Refusal, files, text,
};

use kind::KINDS;
use project::Project;

const NAME: &str = "Manifest";
const UNNAMED: &str = "Unnamed";
const UNREADABLE: &str = "Unreadable";
const LONGEST_VERSION: usize = 15;

#[derive(Default)]
struct Manifest;

impl Plugin for Manifest {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
            permissions: Permissions {
                network: None,
                files: Some(FilesPermission {
                    paths: KINDS.iter().map(|kind| kind.path.to_owned()).collect(),
                    folders: Vec::new(),
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(match found() {
            Ok(project) => Indicator {
                label: project.label.to_owned(),
                value: shown(&project),
            },
            Err(reason) => Indicator {
                label: NAME.to_owned(),
                value: reason.to_owned(),
            },
        })
    }
}

fn found() -> Result<Project, &'static str> {
    for kind in &KINDS {
        match files::read_text(kind.path) {
            Ok(text) => return (kind.read)(&text).ok_or(UNREADABLE),
            Err(Refusal::NotAllowed) => continue,
            Err(Refusal::NotGranted) => return Err("Not granted"),
            Err(Refusal::TooLarge) => return Err("Too large"),
            Err(Refusal::Failed) => return Err(UNREADABLE),
        }
    }
    Err("No manifest")
}

fn shown(project: &Project) -> String {
    let version = project
        .version
        .as_deref()
        .and_then(|version| text::line(version, MAXIMUM_INDICATOR_LENGTH))
        .filter(|version| version.len() <= LONGEST_VERSION && !version.contains(' '));
    let room = version
        .as_ref()
        .map_or(MAXIMUM_INDICATOR_LENGTH, |version| {
            MAXIMUM_INDICATOR_LENGTH - version.len() - 1
        });
    let name = project
        .name
        .as_deref()
        .and_then(|name| text::line(name, room))
        .unwrap_or_else(|| UNNAMED.to_owned());
    match version {
        Some(version) => format!("{name} {version}"),
        None => name,
    }
}

blossom_plugin::plugin!(Manifest);
