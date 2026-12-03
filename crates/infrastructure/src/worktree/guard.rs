use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

use blossom_application::worktree::GitFault;

use super::READING;
use crate::git::{Git, Ran};

const FILTER_PATTERN: &str = "^filter\\.";
const FILTER_PREFIX: &str = "filter.";
const DRIVER_VARIABLES: [&str; 4] = ["clean", "smudge", "process", "required"];
const REQUIRED: &str = "required";
const PROCESS: &str = "process";
const NOT_REQUIRED: &str = "false";
const NONE_FOUND: i32 = 1;

pub(super) struct Guarded<'git> {
    git: &'git Git,
    overrides: Vec<String>,
}

impl<'git> Guarded<'git> {
    pub(super) fn open(git: &'git Git, folder: &Path) -> Result<Self, GitFault> {
        let mut trusted = filters(git, folder, "--system")?;
        trusted.extend(filters(git, folder, "--global")?);
        let mut untrusted = filters(git, folder, "--local")?;
        untrusted.extend(filters(git, folder, "--worktree").unwrap_or_default());
        let mut overrides = Vec::new();
        let mut unrequired = Vec::new();
        for key in untrusted.keys() {
            let Some((name, variable)) = driver(key) else {
                continue;
            };
            if name.contains('=') {
                return Err(GitFault::Failed(String::new()));
            }
            if !DRIVER_VARIABLES.contains(&variable) {
                continue;
            }
            let value = match trusted.get(key) {
                Some(value) => value.as_str(),
                None if variable == REQUIRED => NOT_REQUIRED,
                None => {
                    if variable == PROCESS {
                        unrequired.push(format!("{FILTER_PREFIX}{name}.{REQUIRED}={NOT_REQUIRED}"));
                    }
                    ""
                }
            };
            overrides.extend(["-c".to_owned(), format!("{key}={value}")]);
        }
        for setting in unrequired {
            overrides.extend(["-c".to_owned(), setting]);
        }
        Ok(Self { git, overrides })
    }

    pub(super) fn run(
        &self,
        folder: &Path,
        texts: &[&str],
        patience: Duration,
    ) -> Result<Ran, GitFault> {
        let arguments: Vec<&OsStr> = self
            .overrides
            .iter()
            .map(OsStr::new)
            .chain(texts.iter().map(|text| OsStr::new(*text)))
            .collect();
        self.git.run(folder, &arguments, patience)
    }

    pub(super) fn succeed(
        &self,
        folder: &Path,
        texts: &[&str],
        patience: Duration,
    ) -> Result<Vec<u8>, GitFault> {
        let ran = self.run(folder, texts, patience)?;
        if ran.is_success {
            Ok(ran.output)
        } else {
            Err(GitFault::Failed(ran.said().to_owned()))
        }
    }
}

fn filters(git: &Git, folder: &Path, scope: &str) -> Result<BTreeMap<String, String>, GitFault> {
    let ran = git.run(
        folder,
        &[
            OsStr::new("config"),
            OsStr::new(scope),
            OsStr::new("--includes"),
            OsStr::new("--null"),
            OsStr::new("--get-regexp"),
            OsStr::new(FILTER_PATTERN),
        ],
        READING,
    )?;
    if !ran.is_success {
        return if ran.code == Some(NONE_FOUND) {
            Ok(BTreeMap::new())
        } else {
            Err(GitFault::Failed(ran.said().to_owned()))
        };
    }
    Ok(String::from_utf8_lossy(&ran.output)
        .split('\0')
        .filter_map(|entry| {
            let (key, value) = entry.split_once('\n').unwrap_or((entry, ""));
            (!key.is_empty()).then(|| (key.to_owned(), value.to_owned()))
        })
        .collect())
}

fn driver(key: &str) -> Option<(&str, &str)> {
    key.strip_prefix(FILTER_PREFIX)?.rsplit_once('.')
}
