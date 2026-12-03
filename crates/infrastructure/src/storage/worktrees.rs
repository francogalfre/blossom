use blossom_application::acting::Folder;
use blossom_application::worktree::{MadeWorktree, WorktreeName};
use blossom_domain::time::EpochMilliseconds;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorktreeDocument {
    folder: String,
    branch: String,
    repository: String,
    made_at: u64,
}

impl WorktreeDocument {
    pub(super) fn of(made: &MadeWorktree) -> Self {
        Self {
            folder: made.folder.path().to_owned(),
            branch: made.name.branch(),
            repository: made.repository.path().to_owned(),
            made_at: made.made_at.0,
        }
    }

    pub(super) fn made(&self) -> Option<MadeWorktree> {
        let name = WorktreeName::of_branch(&self.branch)?;
        let repository = Folder::chosen(&self.repository)?;
        let folder = Folder::chosen(&self.folder).filter(|folder| {
            MadeWorktree::folder_of(&repository, &name).as_ref() == Some(folder)
        })?;
        Some(MadeWorktree {
            folder,
            name,
            repository,
            made_at: EpochMilliseconds(self.made_at),
        })
    }
}
