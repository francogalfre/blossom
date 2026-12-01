use blossom_domain::session;

#[derive(uniffi::Enum)]
pub enum StageStatus {
    Pending,
    Working,
    Completed,
    Failed,
    Skipped,
}

impl From<session::StageStatus> for StageStatus {
    fn from(status: session::StageStatus) -> Self {
        match status {
            session::StageStatus::Pending => Self::Pending,
            session::StageStatus::Working => Self::Working,
            session::StageStatus::Completed => Self::Completed,
            session::StageStatus::Failed => Self::Failed,
            session::StageStatus::Skipped => Self::Skipped,
        }
    }
}
