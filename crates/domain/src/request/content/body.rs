use super::FileChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentBody {
    Changes(Vec<FileChange>),
    Command(String),
    Plan(String),
}
