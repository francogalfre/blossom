use std::cmp::Reverse;
use std::collections::{BTreeSet, VecDeque};

use blossom_plugin::{EntryKind, FolderEntry, Refusal, files};

use crate::log::Log;
use crate::tally::Tally;

const LOG_EXTENSION: &str = ".jsonl";
const COMPRESSED_EXTENSION: &str = ".jsonl.zst";
const MAXIMUM_FOLDERS: usize = 1500;
const MAXIMUM_DEPTH: usize = 3;

#[derive(Default)]
pub struct Logs {
    logs: Vec<Log>,
    compressed: Vec<i64>,
    is_partial: bool,
    folders_listed: usize,
    known: BTreeSet<(String, u64, u64)>,
}

impl Logs {
    pub fn found(roots: &[&str]) -> Result<Self, Refusal> {
        let mut found = Self::default();
        let mut refusals = Vec::new();
        for root in roots {
            if let Err(refusal) = found.walk(root) {
                found.is_partial |= matches!(refusal, Refusal::TooLarge | Refusal::Failed);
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

    pub fn is_empty(&self) -> bool {
        self.logs.is_empty() && self.compressed.is_empty()
    }

    pub fn written_for(&self, tally: &mut Tally) -> Vec<&Log> {
        let start = tally.span().start_seconds();
        if self.is_partial {
            tally.read_in_part_before(i64::MAX);
        }
        for modified in self
            .compressed
            .iter()
            .filter(|modified| **modified >= start)
        {
            tally.read_in_part_before(*modified);
        }
        let mut written: Vec<&Log> = self
            .logs
            .iter()
            .filter(|log| log.modified() >= start)
            .collect();
        written.sort_by_key(|log| Reverse(log.modified_seconds));
        written
    }

    fn walk(&mut self, root: &str) -> Result<(), Refusal> {
        let mut waiting: VecDeque<(String, String, usize)> = VecDeque::new();
        for entry in visible(files::entries(root)?) {
            let path = format!("{root}/{}", entry.name);
            match entry.kind {
                EntryKind::Folder => waiting.push_back((path, entry.name, 0)),
                _ => self.keep(entry, path, String::new(), root),
            }
        }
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
            for entry in visible(entries) {
                let path = format!("{folder}/{}", entry.name);
                match entry.kind {
                    EntryKind::Folder if depth < MAXIMUM_DEPTH => {
                        if self.folders_listed + waiting.len() < MAXIMUM_FOLDERS {
                            waiting.push_back((path, project.clone(), depth + 1));
                        } else {
                            self.is_partial = true;
                        }
                    }
                    _ => self.keep(entry, path, project.clone(), root),
                }
            }
        }
        Ok(())
    }

    fn keep(&mut self, entry: FolderEntry, path: String, folder: String, root: &str) {
        if entry.kind != EntryKind::File {
            return;
        }
        if entry.name.ends_with(COMPRESSED_EXTENSION) {
            self.compressed
                .push(i64::try_from(entry.modified_seconds).unwrap_or(i64::MAX));
            return;
        }
        if !entry.name.ends_with(LOG_EXTENSION) {
            return;
        }
        let within_its_root = path[root.len()..].to_owned();
        if self
            .known
            .insert((within_its_root, entry.size, entry.modified_seconds))
        {
            self.logs.push(Log {
                path,
                folder,
                size: entry.size,
                modified_seconds: entry.modified_seconds,
            });
        }
    }
}

fn visible(entries: Vec<FolderEntry>) -> impl Iterator<Item = FolderEntry> {
    entries
        .into_iter()
        .filter(|entry| !entry.name.starts_with('.'))
}
