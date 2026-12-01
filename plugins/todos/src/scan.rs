use blossom_plugin::{EntryKind, Refusal, files};

use crate::mark::{Mark, is_marked};

const IGNORED_FOLDERS: [&str; 11] = [
    "node_modules",
    "target",
    "build",
    "dist",
    "out",
    "vendor",
    "Pods",
    "DerivedData",
    "coverage",
    "venv",
    "__pycache__",
];
const MAXIMUM_FOLDERS: usize = 1000;
const MAXIMUM_FILES: usize = 2000;
const MAXIMUM_BYTES: u64 = 8 * 1024 * 1024;
const MAXIMUM_FILE_SIZE: u64 = 256 * 1024;
const MAXIMUM_DEPTH: usize = 12;
const MAXIMUM_ENTRIES: usize = 20_000;
const KEPT_MARKS: usize = 20;

#[derive(Default)]
pub(crate) struct Scan {
    pub(crate) marks: Vec<Mark>,
    pub(crate) count: usize,
    pub(crate) files_read: usize,
    pub(crate) is_partial: bool,
    folders_listed: usize,
    entries_listed: usize,
    files_opened: usize,
    bytes_opened: u64,
}

impl Scan {
    pub(crate) fn of(root: &str) -> Result<Self, Refusal> {
        let mut scan = Self::default();
        let mut waiting = vec![(String::new(), 0)];
        let mut is_root = true;
        while let Some((folder, depth)) = waiting.pop() {
            if scan.folders_listed == MAXIMUM_FOLDERS || scan.is_spent() {
                scan.is_partial = true;
                break;
            }
            scan.folders_listed += 1;
            let entries = match files::entries(&joined(root, &folder)) {
                Ok(entries) => entries,
                Err(refusal) if is_root => return Err(refusal),
                Err(_) => {
                    scan.is_partial = true;
                    continue;
                }
            };
            is_root = false;
            scan.entries_listed += entries.len();
            if scan.entries_listed > MAXIMUM_ENTRIES {
                scan.is_partial = true;
                break;
            }
            let mut folders = Vec::new();
            for entry in entries {
                let path = joined(&folder, &entry.name);
                match entry.kind {
                    EntryKind::Folder if is_ignored(&entry.name) => {}
                    EntryKind::File if is_hidden(&entry.name) => {}
                    EntryKind::Folder if depth == MAXIMUM_DEPTH => scan.is_partial = true,
                    EntryKind::Folder => folders.push((path, depth + 1)),
                    EntryKind::File => scan.read(root, &path, entry.size),
                    EntryKind::Other => {}
                }
            }
            waiting.extend(folders.into_iter().rev());
        }
        Ok(scan)
    }

    fn is_spent(&self) -> bool {
        self.files_opened == MAXIMUM_FILES || self.bytes_opened >= MAXIMUM_BYTES
    }

    fn read(&mut self, root: &str, path: &str, size: u64) {
        if size > MAXIMUM_FILE_SIZE || self.is_spent() || self.bytes_opened + size > MAXIMUM_BYTES {
            self.is_partial = true;
            return;
        }
        self.files_opened += 1;
        self.bytes_opened += size;
        let Ok(text) = files::read_text(&joined(root, path)) else {
            return;
        };
        self.files_read += 1;
        for (index, line) in text.lines().enumerate() {
            if is_marked(line) {
                self.count += 1;
                if self.marks.len() < KEPT_MARKS {
                    self.marks.push(Mark::found(path, index, line));
                }
            }
        }
    }
}

fn is_ignored(name: &str) -> bool {
    is_hidden(name) || IGNORED_FOLDERS.contains(&name)
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

fn joined(first: &str, second: &str) -> String {
    match (first.is_empty(), second.is_empty()) {
        (true, _) => second.to_owned(),
        (_, true) => first.to_owned(),
        _ => format!("{first}/{second}"),
    }
}
