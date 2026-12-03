use std::fs;
use std::path::Path;

use blossom_application::worktree::{GitFault, Keeping, MadeWorktree, WorktreeCheck};

use super::READING;
use super::guard::Guarded;
use crate::git::Git;

const RECORD_OF_A_WORKTREE: &str = "worktree ";
const LOCKED: &str = "locked";
const SUBMODULES: &str = ".gitmodules";

pub(super) fn check(git: &Git, made: &MadeWorktree) -> Option<WorktreeCheck> {
    let folder = Path::new(made.folder.path());
    let repository = Path::new(made.repository.path());
    if fs::symlink_metadata(folder).is_err() {
        return None;
    }
    let checked = Guarded::open(git, repository)
        .map_err(Some)
        .and_then(|guarded| kept(&guarded, made, folder, repository));
    match checked {
        Ok(Some(keeping)) => Some(WorktreeCheck::Kept(keeping)),
        Ok(None) => Some(WorktreeCheck::Removable),
        Err(Some(fault)) => Some(WorktreeCheck::Unreadable(fault)),
        Err(None) => None,
    }
}

type Checked<Value> = Result<Value, Option<GitFault>>;

fn kept(
    guarded: &Guarded,
    made: &MadeWorktree,
    folder: &Path,
    repository: &Path,
) -> Checked<Option<Keeping>> {
    let listed = guarded
        .succeed(
            repository,
            &["worktree", "list", "--porcelain", "-z"],
            READING,
        )
        .map_err(Some)?;
    let is_locked = locked(&listed, folder).ok_or(None)?;
    if is_locked {
        return Ok(Some(Keeping::Locked));
    }
    if fs::symlink_metadata(folder.join(SUBMODULES)).is_ok() {
        return Ok(Some(Keeping::Submodules));
    }
    let status = guarded
        .succeed(
            folder,
            &[
                "status",
                "--porcelain",
                "-z",
                "--untracked-files=all",
                "--ignore-submodules=all",
            ],
            READING,
        )
        .map_err(Some)?;
    if !status.is_empty() {
        return Ok(Some(Keeping::Changes));
    }
    let branch = made.name.branch();
    let stashes = guarded
        .succeed(repository, &["stash", "list", "--format=%gs"], READING)
        .map_err(Some)?;
    let marks = [format!("WIP on {branch}:"), format!("On {branch}:")];
    if String::from_utf8_lossy(&stashes)
        .lines()
        .any(|stash| marks.iter().any(|mark| stash.starts_with(mark.as_str())))
    {
        return Ok(Some(Keeping::Stash));
    }
    let reference = format!("refs/heads/{branch}");
    let has_branch = guarded
        .run(
            repository,
            &["show-ref", "--verify", "--quiet", &reference],
            READING,
        )
        .map_err(Some)?
        .is_success;
    let excluded = format!("--exclude={branch}");
    let mut counted = vec!["rev-list", "--count", "HEAD"];
    if has_branch {
        counted.push(&reference);
    }
    counted.extend(["--not", &excluded, "--branches", "--tags", "--remotes"]);
    let count = guarded.succeed(folder, &counted, READING).map_err(Some)?;
    let count: u32 = String::from_utf8_lossy(&count)
        .trim()
        .parse()
        .map_err(|_| None)?;
    Ok((count > 0).then_some(Keeping::Commits(count)))
}

fn locked(listed: &[u8], folder: &Path) -> Option<bool> {
    let folder = fs::canonicalize(folder).ok()?;
    let text = String::from_utf8_lossy(listed);
    let mut is_ours = false;
    let mut is_locked = None;
    for line in text.split('\0') {
        if let Some(path) = line.strip_prefix(RECORD_OF_A_WORKTREE) {
            if is_ours {
                break;
            }
            is_ours = fs::canonicalize(path).is_ok_and(|listed| listed == folder);
            if is_ours {
                is_locked = Some(false);
            }
        } else if is_ours && (line == LOCKED || line.starts_with("locked ")) {
            is_locked = Some(true);
        }
    }
    is_locked
}
