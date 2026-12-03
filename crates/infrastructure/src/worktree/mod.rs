mod checking;
mod inspection;
mod making;
mod removal;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use blossom_application::event::Event;
use blossom_application::ports::{EventSink, Worktrees};
use blossom_application::worktree::{
    FolderInspection, GitFault, WorktreeCheck, WorktreeFailure, WorktreeReport, WorktreeTask,
};
use blossom_domain::time::EpochMilliseconds;

use crate::git::Git;

const READING: Duration = Duration::from_secs(10);
const WRITING: Duration = Duration::from_secs(120);

pub struct GitWorktrees {
    home: PathBuf,
    tasks: Sender<WorktreeTask>,
    waiting: Mutex<Option<Receiver<WorktreeTask>>>,
}

impl GitWorktrees {
    pub fn new(home: PathBuf) -> Self {
        let (tasks, waiting) = mpsc::channel();
        Self {
            home,
            tasks,
            waiting: Mutex::new(Some(waiting)),
        }
    }
}

impl Worktrees for GitWorktrees {
    fn start(&self, sink: EventSink) {
        let Some(receiver) = self
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return;
        };
        let home = self.home.clone();
        thread::spawn(move || {
            let git = Git::find(&home);
            for task in receiver {
                sink(vec![Event::WorktreeReported(perform(
                    git.as_ref(),
                    &home,
                    task,
                ))]);
            }
        });
    }

    fn perform(&self, task: WorktreeTask) {
        let _ = self.tasks.send(task);
    }
}

fn perform(git: Option<&Git>, home: &Path, task: WorktreeTask) -> WorktreeReport {
    match (task, git) {
        (WorktreeTask::Inspect(folder), Some(git)) => WorktreeReport::Inspected {
            inspection: inspection::inspect(git, Path::new(folder.path()), home),
            folder,
        },
        (WorktreeTask::Make(order), Some(git)) => WorktreeReport::Made {
            made: making::make(git, &order, now()),
            folder: order.folder,
        },
        (WorktreeTask::Check(made), Some(git)) => match checking::check(git, &made) {
            Some(check) => WorktreeReport::Checked {
                folder: made.folder,
                check,
            },
            None => WorktreeReport::Gone(made.folder),
        },
        (WorktreeTask::Remove(made), Some(git)) => removal::remove(git, made),
        (WorktreeTask::Inspect(folder), None) => WorktreeReport::Inspected {
            folder,
            inspection: FolderInspection::Unreadable(GitFault::Missing),
        },
        (WorktreeTask::Make(order), None) => WorktreeReport::Made {
            folder: order.folder,
            made: Err(WorktreeFailure::Git(GitFault::Missing)),
        },
        (WorktreeTask::Check(made) | WorktreeTask::Remove(made), None) => WorktreeReport::Checked {
            folder: made.folder,
            check: WorktreeCheck::Unreadable(GitFault::Missing),
        },
    }
}

fn now() -> EpochMilliseconds {
    EpochMilliseconds(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or_default(),
    )
}

fn arguments<'text>(texts: &[&'text str]) -> Vec<&'text OsStr> {
    texts.iter().map(|text| OsStr::new(*text)).collect()
}
