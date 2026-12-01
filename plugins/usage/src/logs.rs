use std::collections::VecDeque;

use blossom_plugin::{EntryKind, Refusal, files};

pub(crate) const ROOTS: [&str; 2] = ["~/.claude/projects", "~/.config/claude/projects"];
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
}

impl Logs {
    pub(crate) fn found() -> Result<Self, Refusal> {
        let mut found = Self::default();
        let mut refusals = Vec::new();
        for root in ROOTS {
            if let Err(refusal) = found.walk(root) {
                refusals.push(refusal);
            }
        }
        if refusals.len() < ROOTS.len() {
            Ok(found)
        } else if refusals.contains(&Refusal::NotGranted) {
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
                    EntryKind::File if entry.name.ends_with(LOG_EXTENSION) => self.logs.push(Log {
                        path,
                        folder: project.clone(),
                        size: entry.size,
                        modified_seconds: entry.modified_seconds,
                    }),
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
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}
