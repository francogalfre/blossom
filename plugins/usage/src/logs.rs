use std::collections::{BTreeSet, VecDeque};

use blossom_plugin::{EntryKind, Refusal, files};

pub(crate) const PATHS: [&str; 2] = ["~/.claude/projects", "~/.config/claude/projects"];
pub(crate) const FOLDER: &str = "projects";
const LOG_EXTENSION: &str = ".jsonl";
const MAXIMUM_FOLDERS: usize = 1500;
const MAXIMUM_DEPTH: usize = 3;

pub(crate) struct Log {
    pub(crate) path: String,
    pub(crate) folder: String,
    pub(crate) size: u64,
    pub(crate) modified_seconds: u64,
}

#[derive(Default)]
pub(crate) struct Logs {
    pub(crate) logs: Vec<Log>,
    pub(crate) is_partial: bool,
    folders_listed: usize,
    known: BTreeSet<(String, u64, u64)>,
}

impl Logs {
    pub(crate) fn found() -> Result<Self, Refusal> {
        let chosen = format!("@{FOLDER}");
        let roots: Vec<&str> = PATHS.into_iter().chain([chosen.as_str()]).collect();
        let mut found = Self::default();
        let mut refusals = Vec::new();
        for root in &roots {
            if let Err(refusal) = found.walk(root) {
                refusals.push(refusal);
            }
        }
        if refusals.len() < roots.len() {
            Ok(found)
        } else if refusals
            .iter()
            .all(|refusal| *refusal == Refusal::NotGranted)
        {
            Err(Refusal::NotGranted)
        } else {
            Err(Refusal::NotAllowed)
        }
    }

    fn walk(&mut self, root: &str) -> Result<(), Refusal> {
        let projects = files::entries(root)?;
        let mut waiting: VecDeque<(String, String, usize)> = projects
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Folder && !is_hidden(&entry.name))
            .map(|entry| (format!("{root}/{}", entry.name), entry.name, 0))
            .collect();
        while let Some((folder, project, depth)) = waiting.pop_front() {
            if self.folders_listed == MAXIMUM_FOLDERS {
                self.is_partial = true;
                return Ok(());
            }
            self.folders_listed += 1;
            let Ok(entries) = files::entries(&folder) else {
                self.is_partial = true;
                continue;
            };
            for entry in entries.into_iter().filter(|entry| !is_hidden(&entry.name)) {
                let path = format!("{folder}/{}", entry.name);
                match entry.kind {
                    EntryKind::File if entry.name.ends_with(LOG_EXTENSION) => self.keep(
                        Log {
                            path,
                            folder: project.clone(),
                            size: entry.size,
                            modified_seconds: entry.modified_seconds,
                        },
                        root,
                    ),
                    EntryKind::Folder if depth < MAXIMUM_DEPTH => {
                        if self.folders_listed + waiting.len() < MAXIMUM_FOLDERS {
                            waiting.push_back((path, project.clone(), depth + 1));
                        } else {
                            self.is_partial = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn keep(&mut self, log: Log, root: &str) {
        let within_its_root = log.path[root.len()..].to_owned();
        if self
            .known
            .insert((within_its_root, log.size, log.modified_seconds))
        {
            self.logs.push(log);
        }
    }
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}
