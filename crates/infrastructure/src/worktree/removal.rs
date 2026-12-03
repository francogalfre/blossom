use std::path::Path;

use blossom_application::worktree::{MadeWorktree, WorktreeCheck, WorktreeReport};

use super::guard::Guarded;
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
    let removed = Guarded::open(git, repository).and_then(|guarded| {
        guarded.succeed(
            repository,
            &["worktree", "remove", "--", made.folder.path()],
            WRITING,
        )?;
        Ok(guarded)
    });
    let guarded = match removed {
        Ok(guarded) => guarded,
        Err(fault) => {
            return WorktreeReport::Checked {
                folder: made.folder,
                check: WorktreeCheck::Unreadable(fault),
            };
        }
    };
    let branch = made.name.branch();
    let is_branch_kept = !guarded
        .run(repository, &["branch", "-d", "--", &branch], READING)
        .is_ok_and(|ran| ran.is_success);
    WorktreeReport::Removed {
        folder: made.folder,
        is_branch_kept,
    }
}
