use blossom_domain::session::StageStatus;
use blossom_protocol::session;

pub(crate) fn status(status: session::StageStatus) -> StageStatus {
    match status {
        session::StageStatus::Pending => StageStatus::Pending,
        session::StageStatus::InProgress => StageStatus::Working,
        session::StageStatus::Completed => StageStatus::Completed,
        session::StageStatus::Failed => StageStatus::Failed,
        session::StageStatus::Skipped => StageStatus::Skipped,
    }
}
