use blossom_application::mode;

#[derive(uniffi::Record)]
pub struct ShownRenaming {
    pub session_identifier: String,
    pub title: String,
}

impl From<mode::ShownRenaming> for ShownRenaming {
    fn from(renaming: mode::ShownRenaming) -> Self {
        Self {
            session_identifier: renaming.session_identifier.0,
            title: renaming.title,
        }
    }
}
