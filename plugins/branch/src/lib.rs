#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]

use blossom_plugin::{
    CONTRACT_VERSION, Contributions, FilesPermission, FolderPermission, Indicator,
    MAXIMUM_INDICATOR_LENGTH, Permissions, Plugin, PluginManifest, Refusal, files, text,
};

const NAME: &str = "Branch";
const REPOSITORY: &str = "repository";
const REPOSITORY_TITLE: &str = "Repository";
const GIT: &str = "@repository/.git";
const HEAD: &str = "@repository/.git/HEAD";
const REFERENCE: &str = "ref:";
const BRANCHES: &str = "refs/heads/";
const REFERENCES: &str = "refs/";
const LINKED_GIT: &str = "gitdir:";
const SHORT_COMMIT_LENGTH: usize = 7;
const COMMIT_LENGTHS: [usize; 2] = [40, 64];
const UNREADABLE: &str = "Unreadable";

#[derive(Default)]
struct Branch;

impl Plugin for Branch {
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
                    paths: Vec::new(),
                    folders: vec![FolderPermission {
                        name: REPOSITORY.to_owned(),
                        title: REPOSITORY_TITLE.to_owned(),
                    }],
                }),
            },
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: NAME.to_owned(),
            value: current(),
        })
    }
}

fn current() -> String {
    match files::read_text(HEAD) {
        Ok(head) => named(head.trim()),
        Err(Refusal::NotGranted) => "Choose a repository".to_owned(),
        Err(Refusal::NotAllowed) => match files::read_text(GIT) {
            Ok(link) if link.starts_with(LINKED_GIT) => "Linked worktree or submodule".to_owned(),
            _ => "No repository".to_owned(),
        },
        Err(_) => UNREADABLE.to_owned(),
    }
}

fn named(head: &str) -> String {
    if let Some(reference) = head.strip_prefix(REFERENCE) {
        let reference = reference.trim();
        let name = reference
            .strip_prefix(BRANCHES)
            .or_else(|| reference.strip_prefix(REFERENCES))
            .unwrap_or(reference);
        return text::line(name, MAXIMUM_INDICATOR_LENGTH).unwrap_or_else(|| UNREADABLE.to_owned());
    }
    let is_commit =
        COMMIT_LENGTHS.contains(&head.len()) && head.bytes().all(|byte| byte.is_ascii_hexdigit());
    if is_commit {
        format!("Detached at {}", &head[..SHORT_COMMIT_LENGTH])
    } else {
        UNREADABLE.to_owned()
    }
}

blossom_plugin::plugin!(Branch);
