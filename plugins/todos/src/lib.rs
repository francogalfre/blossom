#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

mod mark;
mod scan;

use blossom_plugin::{
    Block, CONTRACT_VERSION, Chip, Contributions, FilesPermission, FolderPermission, Indicator,
    MAXIMUM_TEXT_LENGTH, Panel, Permissions, Plugin, PluginManifest, Refusal, Row, text,
};

use scan::Scan;

const NAME: &str = "Todos";
const FOLDER_NAME: &str = "folder";
const FOLDER_TITLE: &str = "Folder";
const FOLDER: &str = "@folder";
const UNNAMED: &str = "A file with no readable name";

#[derive(Default)]
struct Todos;

impl Plugin for Todos {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: NAME.to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: true,
            },
            permissions: Permissions {
                network: None,
                files: Some(FilesPermission {
                    paths: Vec::new(),
                    folders: vec![FolderPermission {
                        name: FOLDER_NAME.to_owned(),
                        title: FOLDER_TITLE.to_owned(),
                    }],
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        let value = match Scan::of(FOLDER) {
            Ok(scan) if scan.is_partial => format!("{}+", scan.count),
            Ok(scan) => scan.count.to_string(),
            Err(refusal) => unable(refusal).to_owned(),
        };
        Some(Indicator {
            label: NAME.to_owned(),
            value,
        })
    }

    fn panel(&mut self) -> Option<Panel> {
        let (subtitle, block) = match Scan::of(FOLDER) {
            Ok(scan) => (found(&scan), listed(&scan)),
            Err(refusal) => (needed(refusal).to_owned(), chips(unable(refusal))),
        };
        Some(Panel {
            title: NAME.to_owned(),
            subtitle: Some(subtitle),
            blocks: vec![block],
        })
    }
}

fn found(scan: &Scan) -> String {
    let files = match scan.files_read {
        1 => "1 file".to_owned(),
        count => format!("{count} files"),
    };
    let marks = match scan.count {
        1 => "1 mark".to_owned(),
        count => format!("{count} marks"),
    };
    if scan.is_partial {
        format!("{marks} in {files} read before it stopped at a limit")
    } else {
        format!("{marks} in {files}")
    }
}

fn listed(scan: &Scan) -> Block {
    if scan.marks.is_empty() {
        return chips("No TODO or FIXME");
    }
    let rows = scan
        .marks
        .iter()
        .map(|mark| Row {
            title: text::line(&mark.path, MAXIMUM_TEXT_LENGTH)
                .unwrap_or_else(|| UNNAMED.to_owned()),
            subtitle: mark.text.clone(),
            value: Some(format!("line {}", mark.line)),
            status: None,
        })
        .collect();
    Block::Rows { rows }
}

fn chips(label: &str) -> Block {
    Block::Chips {
        chips: vec![Chip {
            label: label.to_owned(),
        }],
    }
}

fn unable(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotGranted => "Choose a folder",
        Refusal::NotAllowed => "No folder",
        Refusal::TooLarge => "Too many files",
        Refusal::Failed => "Unreadable",
    }
}

fn needed(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotGranted => "Choose its folder in Settings to look",
        Refusal::NotAllowed => "The folder chosen is not there any more",
        Refusal::TooLarge => "The folder holds more than it can list",
        Refusal::Failed => "The path does not lead to a folder",
    }
}

blossom_plugin::plugin!(Todos);
