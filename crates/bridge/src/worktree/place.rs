use blossom_application::fresh;

#[derive(uniffi::Enum, Clone, Copy, PartialEq, Eq)]
pub enum WorkPlace {
    Folder,
    NewWorktree,
}

impl From<fresh::WorkPlace> for WorkPlace {
    fn from(place: fresh::WorkPlace) -> Self {
        match place {
            fresh::WorkPlace::Folder => Self::Folder,
            fresh::WorkPlace::NewWorktree => Self::NewWorktree,
        }
    }
}

impl From<WorkPlace> for fresh::WorkPlace {
    fn from(place: WorkPlace) -> Self {
        match place {
            WorkPlace::Folder => Self::Folder,
            WorkPlace::NewWorktree => Self::NewWorktree,
        }
    }
}
