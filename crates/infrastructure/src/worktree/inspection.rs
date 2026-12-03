use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::acting::Folder;
use blossom_application::worktree::{FolderInspection, GitFault, WorktreeBase};

use super::READING;
use super::guard::Guarded;
use crate::git::Git;

const NAME_OF_THE_GIT_FOLDER: &str = ".git";
const SUBMODULES: &str = ".gitmodules";
const MIDWAY: [&str; 6] = [
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "BISECT_LOG",
    "rebase-merge",
    "rebase-apply",
];

pub(super) fn inspect(git: &Git, folder: &Path, home: &Path) -> FolderInspection {
    if !is_below_a_repository(folder, home) {
        return FolderInspection::NotARepository;
    }
    match Guarded::open(git, folder).map(|guarded| described(&guarded, folder, home)) {
        Ok(Ok(inspection) | Err(inspection)) => inspection,
        Err(fault) => FolderInspection::Unreadable(fault),
    }
}

fn described(
    guarded: &Guarded,
    folder: &Path,
    home: &Path,
) -> Result<FolderInspection, FolderInspection> {
    let kind = lines(guarded.succeed(
        folder,
        &["rev-parse", "--is-bare-repository", "--is-inside-work-tree"],
        READING,
    ))?;
    if kind != ["false", "true"] {
        return Ok(FolderInspection::Bare);
    }
    let places = lines(guarded.succeed(
        folder,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-dir",
            "--git-common-dir",
            "--show-toplevel",
            "--show-prefix",
        ],
        READING,
    ))?;
    let [git_folder, common_folder, top, within] = places.as_slice() else {
        return Err(unreadable());
    };
    let top = PathBuf::from(top);
    if top == home || top.parent().is_none() {
        return Ok(FolderInspection::NotARepository);
    }
    let common_folder = PathBuf::from(common_folder);
    if common_folder.file_name() != Some(NAME_OF_THE_GIT_FOLDER.as_ref()) {
        return Ok(FolderInspection::Bare);
    }
    let main = common_folder.parent().ok_or_else(unreadable)?;
    if MIDWAY
        .iter()
        .any(|marker| fs::symlink_metadata(Path::new(git_folder).join(marker)).is_ok())
    {
        return Ok(FolderInspection::Midway);
    }
    let commit = guarded
        .run(
            folder,
            &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
            READING,
        )
        .map_err(FolderInspection::Unreadable)?;
    if !commit.is_success {
        return Ok(FolderInspection::Unborn);
    }
    let branch = guarded
        .run(
            folder,
            &["symbolic-ref", "--quiet", "--short", "HEAD"],
            READING,
        )
        .map_err(FolderInspection::Unreadable)?;
    let status = guarded
        .succeed(
            folder,
            &[
                "status",
                "--porcelain",
                "-z",
                "--untracked-files=normal",
                "--ignore-submodules=all",
            ],
            READING,
        )
        .map_err(FolderInspection::Unreadable)?;
    let repository = main
        .to_str()
        .and_then(Folder::chosen)
        .ok_or_else(unreadable)?;
    Ok(FolderInspection::Offered(WorktreeBase {
        repository,
        within: within.trim_matches('/').to_owned(),
        commit: text(&commit.output).ok_or_else(unreadable)?,
        branch: branch.is_success.then(|| text(&branch.output)).flatten(),
        has_changes: !status.is_empty(),
        has_submodules: fs::symlink_metadata(top.join(SUBMODULES)).is_ok(),
    }))
}

fn is_below_a_repository(folder: &Path, home: &Path) -> bool {
    folder
        .ancestors()
        .take_while(|above| *above != home && above.parent().is_some())
        .any(|above| {
            fs::symlink_metadata(above.join(NAME_OF_THE_GIT_FOLDER)).is_ok()
                || (above.join("HEAD").is_file() && above.join("objects").is_dir())
        })
}

fn lines(output: Result<Vec<u8>, GitFault>) -> Result<Vec<String>, FolderInspection> {
    let output = output.map_err(FolderInspection::Unreadable)?;
    let text = String::from_utf8(output).map_err(|_| unreadable())?;
    Ok(text
        .strip_suffix('\n')
        .unwrap_or(&text)
        .split('\n')
        .map(str::to_owned)
        .collect())
}

fn text(output: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(output).ok()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn unreadable() -> FolderInspection {
    FolderInspection::Unreadable(GitFault::Failed(String::new()))
}
