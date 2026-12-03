#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitFault {
    Missing,
    Slow,
    Failed(String),
}
