use std::fs;
use std::iter;
use std::path::Path;

use blossom_application::worktree::limits::MOST_NUMBERED_NAMES;
use blossom_application::worktree::{MadeWorktree, WorktreeFailure, WorktreeName, WorktreeOrder};
use blossom_domain::time::EpochMilliseconds;

use super::guard::Guarded;
use super::{READING, WRITING};
use crate::git::Git;

pub(super) fn make(
    git: &Git,
    order: &WorktreeOrder,
    made_at: EpochMilliseconds,
) -> Result<MadeWorktree, WorktreeFailure> {
    let repository = Path::new(order.repository.path());
    let guarded = Guarded::open(git, repository).map_err(WorktreeFailure::Git)?;
    let names: Vec<WorktreeName> = if order.is_typed {
        vec![order.name.clone()]
    } else {
        iter::once(order.name.clone())
            .chain((2..=MOST_NUMBERED_NAMES).map(|number| order.name.numbered(number)))
            .collect()
    };
    let mut taken = WorktreeFailure::BranchTaken(order.name.branch());
    for name in names {
        let folder =
            MadeWorktree::folder_of(&order.repository, &name).ok_or(WorktreeFailure::Unnamed)?;
        let branch = name.branch();
        if fs::symlink_metadata(folder.path()).is_ok() {
            taken = WorktreeFailure::FolderTaken(folder.path().to_owned());
            continue;
        }
        let reference = format!("refs/heads/{branch}");
        let known = guarded
            .run(
                repository,
                &["show-ref", "--verify", "--quiet", &reference],
                READING,
            )
            .map_err(WorktreeFailure::Git)?;
        if known.is_success {
            taken = WorktreeFailure::BranchTaken(branch);
            continue;
        }
        guarded
            .succeed(
                Path::new(order.folder.path()),
                &[
                    "worktree",
                    "add",
                    "-b",
                    &branch,
                    "--",
                    folder.path(),
                    &order.commit,
                ],
                WRITING,
            )
            .map_err(WorktreeFailure::Git)?;
        return Ok(MadeWorktree {
            folder,
            name,
            repository: order.repository.clone(),
            made_at,
        });
    }
    Err(taken)
}
