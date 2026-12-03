use blossom_domain::time::EpochMilliseconds;

use super::WorktreeName;
use crate::acting::Folder;

const SUFFIX_OF_THE_PLACE: &str = ".worktrees";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeWorktree {
    pub folder: Folder,
    pub name: WorktreeName,
    pub repository: Folder,
    pub made_at: EpochMilliseconds,
}

impl MadeWorktree {
    pub fn place(repository: &Folder) -> Option<Folder> {
        let path = repository.path().trim_end_matches('/');
        Folder::chosen(&format!("{path}{SUFFIX_OF_THE_PLACE}"))
    }

    pub fn folder_of(repository: &Folder, name: &WorktreeName) -> Option<Folder> {
        let place = Self::place(repository)?;
        Folder::chosen(&format!("{}/{}", place.path(), name.text()))
    }

    pub fn holds(&self, folder: &Folder) -> bool {
        let root = self.folder.path().trim_end_matches('/');
        folder
            .path()
            .strip_prefix(root)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    pub fn within(&self, relative: &str) -> Option<Folder> {
        let relative = relative.trim_matches('/');
        if relative.is_empty() {
            return Some(self.folder.clone());
        }
        let root = self.folder.path().trim_end_matches('/');
        Folder::chosen(&format!("{root}/{relative}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(path: &str) -> Folder {
        Folder::chosen(path).unwrap()
    }

    #[test]
    fn a_worktree_lives_next_to_its_repository_and_holds_the_folders_below_it() {
        let repository = folder("/Users/you/blossom");
        let name = WorktreeName::of("fix tests").unwrap();
        let made = MadeWorktree {
            folder: MadeWorktree::folder_of(&repository, &name).unwrap(),
            name,
            repository,
            made_at: EpochMilliseconds(0),
        };

        assert_eq!(made.folder.path(), "/Users/you/blossom.worktrees/fix-tests");
        assert!(made.holds(&folder("/Users/you/blossom.worktrees/fix-tests")));
        assert!(made.holds(&folder("/Users/you/blossom.worktrees/fix-tests/apps/web")));
        assert!(!made.holds(&folder("/Users/you/blossom.worktrees/fix-tests-2")));
        assert!(!made.holds(&folder("/Users/you/blossom")));
        assert_eq!(
            made.within("apps/web/").unwrap().path(),
            "/Users/you/blossom.worktrees/fix-tests/apps/web"
        );
        assert_eq!(made.within("").unwrap(), made.folder);
        assert_eq!(made.within("../other"), None);
    }
}
