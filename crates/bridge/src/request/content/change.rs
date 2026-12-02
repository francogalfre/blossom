use blossom_domain::request;

#[derive(uniffi::Record)]
pub struct FileChange {
    pub file_name: String,
    pub before: Option<String>,
    pub after: String,
}

impl From<request::FileChange> for FileChange {
    fn from(change: request::FileChange) -> Self {
        Self {
            file_name: change.file_name,
            before: change.before,
            after: change.after,
        }
    }
}
