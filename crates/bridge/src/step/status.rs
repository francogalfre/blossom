use blossom_domain::session;

#[derive(uniffi::Enum)]
pub enum StepStatus {
    Pending,
    Working,
    Completed,
    Failed,
}

impl From<session::StepStatus> for StepStatus {
    fn from(status: session::StepStatus) -> Self {
        match status {
            session::StepStatus::Pending => Self::Pending,
            session::StepStatus::Working => Self::Working,
            session::StepStatus::Completed => Self::Completed,
            session::StepStatus::Failed => Self::Failed,
        }
    }
}
