use blossom_domain::session;

#[derive(uniffi::Record)]
pub struct SessionProgress {
    pub completed: u64,
    pub total: u64,
    pub fraction: f64,
}

impl From<session::Progress> for SessionProgress {
    fn from(progress: session::Progress) -> Self {
        Self {
            completed: progress.completed(),
            total: progress.total(),
            fraction: progress.fraction(),
        }
    }
}
