#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageStatus {
    Pending,
    Working,
    Completed,
    Failed,
    Skipped,
}
