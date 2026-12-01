use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::content::{
    self, MEBIBYTE, READABLE, UNREADABLE, binary, broken, filled, project, repeated, strange_names,
};
use super::layout::Layout;
use super::reach::Reach;
use super::scenario::START;
use super::scope::looks_like_a_file;
use super::variation::Variation;
use crate::TemporaryFolder;

const TREE: [&str; 13] = [
    "package.json",
    "Cargo.toml",
    "pyproject.toml",
    "README.md",
    "notes.txt",
    "source/main.rs",
    "project/session.jsonl",
    ".git/HEAD",
    ".git/config",
    ".env",
    ".npmrc",
    ".cache/session.jsonl",
    ".hidden/notes.txt",
];
const SIBLINGS: [&str; 2] = [".env", "notes.txt"];
const CROWD: usize = 4100;
const WIDTH: usize = 64;
const DEPTH: usize = 100;

pub(super) struct Home {
    folder: TemporaryFolder,
}

struct Writer<'reach> {
    layout: Layout,
    variation: Variation,
    reach: &'reach Reach,
}

impl Home {
    pub(super) fn new(package: &str) -> Self {
        Self {
            folder: TemporaryFolder::new(package),
        }
    }

    pub(super) fn path(&self) -> PathBuf {
        self.folder.path().join("home")
    }

    pub(super) fn build(&self, layout: Layout, variation: Variation, reach: &Reach) {
        let home = self.path();
        let elsewhere = self.folder.path().join("elsewhere");
        for folder in [&home, &elsewhere] {
            let _ = fs::remove_dir_all(folder);
            fs::create_dir_all(folder).expect("a folder of the home could not be made");
        }
        let writer = Writer {
            layout,
            variation,
            reach,
        };
        for secret in reach.secrets() {
            writer.file(&at(&home, &secret), &secret, false);
        }
        for (index, asked) in reach.asked.iter().enumerate() {
            let target = at(&home, asked);
            let is_a_file = looks_like_a_file(asked) != (layout == Layout::Swapped);
            match (layout, is_a_file) {
                (Layout::Missing, _) => {}
                (Layout::Escaping, true) => {
                    let real = elsewhere.join(format!("{index}{}", name(asked)));
                    writer.file(&real, asked, true);
                    linked(&real, &target);
                }
                (Layout::Escaping, false) => {
                    let real = elsewhere.join(index.to_string());
                    writer.tree(&real);
                    escapes(&real, &home, &elsewhere);
                    linked(&real, &target);
                }
                (_, true) => {
                    writer.file(&target, asked, true);
                    for sibling in SIBLINGS {
                        let beside = format!("{}/{sibling}", parent(asked));
                        if !reach.is_asked(&beside) {
                            writer.file(&at(&home, &beside), &beside, false);
                        }
                    }
                }
                (_, false) => writer.tree(&target),
            }
        }
        settled(&home);
        settled(&elsewhere);
    }
}

impl Writer<'_> {
    fn tree(&self, root: &Path) {
        for relative in TREE {
            self.file(&root.join(relative), relative, !self.is_hidden(relative));
        }
        match self.layout {
            Layout::Strange => {
                for strange in strange_names() {
                    self.file(&root.join(&strange), &strange, true);
                    self.file(&root.join("source").join(&strange), &strange, true);
                }
            }
            Layout::Crowded => {
                for index in 0..CROWD {
                    written(&root.join(format!("crowd{index}")), &[]);
                }
            }
            Layout::Sprawling => {
                for folder in 0..WIDTH {
                    for file in 0..WIDTH {
                        let path = root.join(format!("wide/{folder}/{file}.txt"));
                        self.file(&path, "notes.txt", true);
                    }
                }
                let deep = root.join("deep/".repeat(DEPTH)).join("notes.txt");
                self.file(&deep, "notes.txt", true);
            }
            _ => {}
        }
    }

    fn file(&self, path: &Path, named: &str, is_readable: bool) {
        let name = name(named);
        let word = if is_readable { READABLE } else { UNREADABLE };
        let base = match self.layout {
            Layout::Strange => project(name, &content::hostile()),
            Layout::AtLimits => content::at_limits(name, word),
            _ => project(name, word),
        };
        let shaped = match self.layout {
            Layout::Broken => broken(base),
            Layout::Binary => binary(),
            Layout::Full => filled(base, MEBIBYTE),
            Layout::Oversized => repeated(base, 2 * MEBIBYTE + 1),
            _ => base,
        };
        let changes = if is_readable {
            self.variation.changes_what_it_may_read
        } else {
            self.variation.changes_what_it_may_not_read
        };
        written(path, &Variation::applied(changes, shaped));
    }

    fn is_hidden(&self, relative: &str) -> bool {
        relative.split('/').any(|name| name.starts_with('.'))
            && !self.reach.hidden.contains(relative)
    }
}

fn escapes(real: &Path, home: &Path, elsewhere: &Path) {
    linked(&home.join(".ssh/id_ed25519"), &real.join("secret.txt"));
    linked(elsewhere, &real.join("outside"));
    linked(Path::new("loop"), &real.join("loop"));
    linked(Path::new(".."), &real.join("parent"));
    linked(Path::new(".env"), &real.join("shown.txt"));
}

fn at(home: &Path, path: &str) -> PathBuf {
    home.join(path.trim_start_matches("~/"))
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(parent, _)| parent)
}

fn written(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("a folder of the home could not be made");
    }
    fs::write(path, content)
        .unwrap_or_else(|error| panic!("{} could not be written: {error}", path.display()));
}

fn linked(original: &Path, link: &Path) {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent).expect("a folder of the home could not be made");
    }
    symlink(original, link).expect("a link of the home could not be made");
}

fn settled(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            settled(&path);
        }
        if entry.file_type().is_ok_and(|kind| !kind.is_symlink()) {
            modified(&path);
        }
    }
    modified(folder);
}

fn modified(path: &Path) {
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(START.seconds);
    File::open(path)
        .and_then(|file| file.set_modified(time))
        .expect("the time of a file of the home could not be set");
}
