use std::ffi::OsStr;
use std::path::Path;

use blossom_application::worktree::{MadeWorktree, WorktreeCheck, WorktreeReport};

use super::{READING, WRITING, checking};
use crate::git::Git;

pub(super) fn remove(git: &Git, made: MadeWorktree) -> WorktreeReport {
    match checking::check(git, &made) {
        None => return WorktreeReport::Gone(made.folder),
        Some(WorktreeCheck::Removable) => {}
        Some(check) => {
            return WorktreeReport::Checked {
                folder: made.folder,
                check,
            };
        }
    }
    let repository = Path::new(made.repository.path());
    let removed = git.succeed(
        repository,
        &[
            OsStr::new("worktree"),
            OsStr::new("remove"),
            OsStr::new("--"),
            OsStr::new(made.folder.path()),
        ],
        WRITING,
    );
    if let Err(fault) = removed {
        return WorktreeReport::Checked {
            folder: made.folder,
            check: WorktreeCheck::Unreadable(fault),
        };
    }
    let branch = made.name.branch();
    let is_branch_kept = !git
        .run(
            repository,
            &[
                OsStr::new("branch"),
                OsStr::new("-d"),
                OsStr::new("--"),
                OsStr::new(&branch),
            ],
            READING,
        )
        .is_ok_and(|ran| ran.is_success);
    WorktreeReport::Removed {
        folder: made.folder,
        is_branch_kept,
    }
}
